//! A linked terminal can supply text or receive it,
//! but never both ends of the same route.
use ratspace_component::workspace::Input;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Source {
    pub pane: String,
    pub port: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub pane: String,
    pub app: Option<String>,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub(super) struct Route {
    pub from: Option<Source>,
    pub to: Option<Target>,
}

impl Route {
    pub fn reconcile(
        &mut self,
        links: &[Input],
        next_source: isize,
        next_target: isize,
        destination: Option<&str>,
    ) {
        let mut sources = sources(links);
        // An outward drag reserves this pane as the receiver, even when wired first.
        // Explicit source cycling can still swap the two ends.
        if next_source == 0
            && let Some(id) = destination
        {
            sources.retain(|s| s.pane != id);
        }
        let from = sources.iter().position(|s| Some(s) == self.from.as_ref());
        // Prefer a newly connected producer to the shell that launched us.
        let prefer_producer = next_source == 0
            && next_target == 0
            && self.to.is_none()
            && self.from.as_ref().is_some_and(|s| s.port == "screen");
        self.from = if sources.is_empty() {
            None
        } else {
            let at = if prefer_producer {
                0
            } else {
                from.map_or(0, |i| {
                    (i as isize + next_source).rem_euclid(sources.len() as isize) as usize
                })
            };
            Some(sources[at].clone())
        };

        let targets = links
            .iter()
            .filter(|input| {
                input.component.is_none()
                    && !input.dialog
                    && self.from.as_ref().is_none_or(|s| s.pane != input.id)
            })
            .map(|i| Target {
                pane: i.id.clone(),
                app: i.app.clone(),
            })
            .collect::<Vec<_>>();
        let selected = destination.or_else(|| self.to.as_ref().map(|t| t.pane.as_str()));
        let current = targets
            .iter()
            .position(|t| Some(t.pane.as_str()) == selected);
        self.to = if targets.is_empty() {
            None
        } else {
            let at = current.map_or(0, |i| {
                (i as isize + next_target).rem_euclid(targets.len() as isize) as usize
            });
            Some(targets[at].clone())
        };
    }
}

fn sources(links: &[Input]) -> Vec<Source> {
    let mut sources = vec![];
    for input in links {
        let default = match input.component.as_deref() {
            Some("watcher") => "changed",
            Some("explorer") => "file",
            Some("window-capture") => "screenshot",
            Some("runner") => "latest",
            Some("prompt-builder") => "prompt",
            Some("diff") => "diff",
            _ => "",
        };
        for port in [
            "changed",
            "diff",
            "screenshot",
            "file",
            "prompt",
            "text",
            "latest",
            "errors",
        ] {
            if port == default || input.state.contains_key(port) {
                sources.push(Source {
                    pane: input.id.clone(),
                    port: port.into(),
                });
            }
        }
    }
    sources.extend(
        links
            .iter()
            .filter(|i| i.component.is_none() && i.app.is_none() && !i.dialog)
            .map(|i| Source {
                pane: i.id.clone(),
                port: "screen".into(),
            }),
    );
    sources
}

impl Source {
    pub fn file(&self) -> bool {
        matches!(self.port.as_str(), "changed" | "screenshot" | "file")
    }

    pub fn values(&self, value: &Value) -> Vec<String> {
        if self.port == "changed" {
            return value
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|s| s.starts_with('/') && !s.contains(char::is_control))
                .take(128)
                .map(String::from)
                .collect();
        }
        let Some(text) = value.as_str() else {
            return vec![];
        };
        if self.file() {
            return if text.starts_with('/') && !text.contains(char::is_control) {
                vec![text.into()]
            } else {
                vec![]
            };
        }
        let clean = text
            .replace('\t', "    ")
            .replace(|c: char| c.is_control() && c != '\n', "");
        if clean.trim().is_empty() {
            vec![]
        } else {
            vec![clean.trim_end().into()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn wiring_output_first_reserves_it_and_cycling_can_swap_ends() {
        let inputs: Vec<Input> = serde_json::from_value(json!([
            {"id":"out","data":null}, {"id":"in","data":null}, {"id":"other","data":null}
        ]))
        .unwrap();
        let mut route = Route::default();
        route.reconcile(&inputs[..1], 0, 0, Some("out"));
        assert!(route.from.is_none());
        assert_eq!(route.to.as_ref().unwrap().pane, "out");
        route.reconcile(&inputs, 0, 0, Some("out"));
        assert_eq!(route.from.as_ref().unwrap().pane, "in");
        route.reconcile(&inputs, 0, 1, Some("out"));
        assert_eq!(route.to.as_ref().unwrap().pane, "other");
        route.reconcile(&inputs, 0, 0, Some("other"));
        assert_eq!(route.from.as_ref().unwrap().pane, "in");
        route.reconcile(&inputs, 1, 0, Some("other"));
        assert_eq!(route.from.as_ref().unwrap().pane, "other");
        assert_ne!(route.to.unwrap().pane, "other");
    }

    #[test]
    fn one_terminal_becomes_a_destination_when_a_producer_connects() {
        let mut inputs: Vec<Input> = serde_json::from_value(json!([{"id":"one","data":null},
            {"id":"two","component":"watcher","data":null},
            {"id":"three","app":"app-1","data":null}]))
        .unwrap();
        let mut route = Route::default();
        route.reconcile(&inputs[..1], 0, 0, None);
        assert!(route.to.is_none());
        route.reconcile(&inputs, 0, 0, None);
        assert_eq!(route.from.as_ref().unwrap().port, "changed");
        assert_eq!(route.to.as_ref().unwrap().pane, "one");
        route.reconcile(&inputs, 0, 1, None);
        assert_eq!(route.to.as_ref().unwrap().app.as_deref(), Some("app-1"));
        inputs[2].app = None;
        route.reconcile(&inputs, 0, 0, None);
        assert_eq!(route.to.as_ref().unwrap().app, None);
        route.reconcile(&inputs, 1, 0, None);
        assert_ne!(route.from.unwrap().pane, route.to.unwrap().pane);
    }

    #[test]
    fn filters_control_codes_and_keeps_paths_separate() {
        let mut source = Source {
            pane: "a".into(),
            port: "changed".into(),
        };
        assert_eq!(
            source.values(&json!(["/a b", "/c", "relative", "/bad\nname"])),
            ["/a b", "/c"]
        );
        source.port = "text".into();
        assert_eq!(source.values(&json!("ok\r\n\u{1b}[201~\n")), ["ok\n[201~"]);
    }
}
