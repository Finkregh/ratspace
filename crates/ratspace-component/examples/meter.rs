//! Count bytes from connected terminals. Send a label or reset from the CLI.
use ratspace_component::prelude::*;
use std::collections::BTreeMap;

const LABEL: Port<String> = Port::state("label");
const RESET: Port<()> = Port::signal("reset");
const TOTAL: Port<u64> = Port::state("total");

#[derive(Default)]
struct Meter {
    sources: BTreeMap<String, (String, u64)>,
    published: Option<u64>,
}

impl Component for Meter {
    fn ports(&self) -> Ports {
        Ports::new()
            .input(LABEL)
            .input(RESET)
            .input(TERMINAL_OUTPUT)
            .output(TOTAL)
    }

    fn message(&mut self, message: &PortMessage) -> bool {
        let (label, bytes) = self.sources.entry(message.source.clone()).or_default();
        if let Ok(Some(name)) = LABEL.read(message) {
            *label = name;
        } else if let Ok(Some(())) = RESET.read(message) {
            *bytes = 0;
        } else if let Ok(Some(chunk)) = TERMINAL_OUTPUT.read(message)
            && let Ok(data) = chunk.bytes()
        {
            *bytes += data.len() as u64;
        } else {
            return false;
        }
        true
    }

    fn disconnected(&mut self, source: &str) -> bool {
        self.sources.remove(source).is_some()
    }

    fn render(&mut self, buffer: &mut Buffer) {
        let total = self.sources.values().map(|(_, bytes)| bytes).sum();
        let mut lines = vec![Line::from(format!("Received {total} bytes")).yellow()];
        for (id, (name, bytes)) in &self.sources {
            let label = if name.is_empty() { id } else { name };
            lines.push(Line::from(format!("{label}  {bytes}")));
        }
        Paragraph::new(lines).render(buffer.area, buffer);
        // Publish once per changed batch, never once per byte.
        if self.published != Some(total) && TOTAL.send(&total).is_ok() {
            self.published = Some(total);
        }
    }
}

fn main() -> std::io::Result<()> {
    run(Meter::default())
}
