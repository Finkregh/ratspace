//! Publishing commits the draft. Only live samples use the partial stream.
//! A signal can control the microphone only after this pane opts in.
mod draft;
mod view;

use super::{TEXT_INPUT, automation::LATEST, output, prompt_builder::PROMPT};
use crate::voice::{Backend, Settings, Setup, Task, Update, Wave, clean};
use anyhow::{Context, Result, ensure};
use draft::Draft;
use ratspace_component::{EventSender, prelude::*};
use serde_json::json;
use std::time::Instant;

const RECORD: Port<()> = Port::signal("record");
const STOP: Port<()> = Port::signal("stop");
const CANCEL: Port<()> = Port::signal("cancel");
const RECORDING: Port<bool> = Port::state("recording");
const PARTIAL: Port<String> = Port::stream("partial");

type Events = EventSender<(u64, Update)>;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Ready,
    Setup,
    Downloading,
    Recording,
    Transcribing,
    Reading,
}

struct Voice {
    settings: Settings,
    setup: Option<Setup>,
    events: Events,
    generation: u64,
    task: Option<Task>,
    mode: Mode,
    started: Instant,
    wave: Wave,
    partial: String,
    draft: Draft,
    language: usize,
    signals: bool,
    source: Option<String>,
    note: String,
    initialized: bool,
    page: u16,
}

pub(super) fn run() -> Result<()> {
    let settings = crate::config::Config::load()?.voice;
    ratspace_component::run_with_events(
        |events| Voice {
            events,
            settings,
            setup: None,
            generation: 0,
            task: None,
            mode: Mode::Ready,
            started: Instant::now(),
            wave: Wave::default(),
            partial: String::new(),
            draft: Draft::default(),
            language: 0,
            signals: false,
            source: None,
            note: String::new(),
            initialized: false,
            page: 0,
        },
        Voice::update,
    )?;
    Ok(())
}

impl Voice {
    fn callback(&mut self) -> impl Fn(Update) + Send + 'static + use<> {
        self.generation += 1;
        let generation = self.generation;
        let tx = self.events.clone();
        move |update| {
            tx.send((generation, update));
        }
    }

    fn set_mode(&mut self, mode: Mode) {
        let recording = mode == Mode::Recording;
        if (self.mode == Mode::Recording) != recording {
            let _ = RECORDING.send(&recording);
        }
        self.mode = mode;
    }

    fn backend(&mut self, next: Option<Backend>) -> Result<()> {
        let mut params = json!({"id":std::env::var("RATSPACE_PANE")?});
        if let Some(backend) = next {
            params["backend"] = json!(backend);
        }
        let reply = workspace::call("component.voice", &params)?;
        if let Some(value) = reply.get("backend") {
            self.settings.backend = serde_json::from_value(value.clone())?;
        }
        Ok(())
    }

    fn show_setup(&mut self) -> Result<()> {
        self.setup = Some(self.settings.setup()?);
        self.note.clear();
        self.signals = false;
        self.set_mode(Mode::Setup);
        Ok(())
    }

    fn record(&mut self) -> Result<()> {
        self.backend(None)?;
        self.task = Some(Task::record(
            self.settings.clone(),
            self.settings.languages[self.language].clone(),
            self.callback(),
        )?);
        self.page = 0;
        self.wave = Wave::default();
        self.started = Instant::now();
        self.note.clear();
        self.set_mode(Mode::Recording);
        Ok(())
    }

    fn stop(&mut self) {
        if self.mode == Mode::Recording
            && let Some(task) = &self.task
        {
            task.stop();
            self.set_mode(Mode::Transcribing);
        }
    }

    fn disarm(&mut self) {
        if self.signals {
            self.signals = false;
            self.note = "Recording signals disabled".into();
        }
        self.cancel();
    }

    fn cancel(&mut self) {
        if self.task.take().is_some() {
            self.partial.clear();
            self.note = "Cancelled".into();
            self.set_mode(Mode::Ready);
        }
    }

    fn update(&mut self, (generation, event): (u64, Update)) -> bool {
        if generation != self.generation || self.task.is_none() {
            return false;
        }
        match event {
            Update::Level(value) => self.wave.push(value),
            Update::Progress(note) => self.note = note,
            Update::Partial(text) => {
                let _ = PARTIAL.send(&text);
                self.partial = text;
            }
            Update::Transcribing => self.set_mode(Mode::Transcribing),
            Update::Finished(result) => {
                let reading = self.mode == Mode::Reading;
                let download = self.mode == Mode::Downloading;
                self.task = None;
                if download {
                    self.mode = Mode::Setup;
                    self.setup = self.settings.setup().ok();
                    self.note = result.err().map(|e| e.to_string()).unwrap_or_default();
                    return true;
                }
                self.set_mode(Mode::Ready);
                self.partial.clear();
                self.note = match result {
                    Err(e) => e.to_string(),
                    Ok(_) if reading => "Finished reading".into(),
                    Ok(text) => {
                        self.draft.replace(text, self.settings.history);
                        "Review before sending".into()
                    }
                };
            }
        }
        true
    }

    fn publish(&mut self) -> Result<()> {
        let text = clean(&self.draft.text);
        ensure!(!text.is_empty(), "Record or type a draft first");
        ensure!(
            serde_json::to_string(&text)?.len() <= 8192,
            "Shorten this draft to fit an 8 KiB message"
        );
        let (_, destination) = output::inputs()?;
        let receipt = TEXT_INPUT.send(&text)?;
        self.note = if let Some(dest) = destination {
            dest.paste(&text, false, true)?
        } else if receipt.dropped > 0 {
            "A connected pane was busy".into()
        } else if receipt.delivered == 0 {
            "Published · connect Voice to Prompt Builder or a terminal".into()
        } else {
            "Published to connected components".into()
        };
        Ok(())
    }

    fn read_input(&mut self, next: bool) -> Result<()> {
        let sources = workspace::inputs()?;
        let mut sources = sources
            .iter()
            .filter(|s| s.is_terminal() || s.component.is_some())
            .peekable();
        let first = *sources
            .peek()
            .context("Connect a terminal or component to Voice first")?;
        let mut input = first;
        if let Some(id) = &self.source
            && let Some(current) = sources.find(|s| &s.id == id)
        {
            input = if next {
                sources.next().unwrap_or(first)
            } else {
                current
            };
        }
        self.source = Some(input.id.clone());
        let title = if input.title.is_empty() {
            &input.id
        } else {
            &input.title
        };
        if next {
            self.note = format!("Read from {title}");
            return Ok(());
        }
        let text = match ["text", "prompt", "latest"]
            .iter()
            .find_map(|k| input.state.get(*k)?.as_str().filter(|t| !t.is_empty()))
        {
            Some(s) => clean(s),
            None => {
                let capture = workspace::call(
                    "pane.capture",
                    &json!({
                        "id": input.id, "selection": true, "visible": true
                    }),
                )?;
                clean(capture["text"].as_str().unwrap_or_default())
            }
        };
        ensure!(!text.is_empty(), "No text to read");
        self.task = Some(Task::speak(
            self.settings.reader.clone(),
            text,
            self.callback(),
        )?);
        self.set_mode(Mode::Reading);
        self.note = format!("Reading {title}");
        Ok(())
    }

    fn handle(&mut self, event: Event) -> Result<bool> {
        if let Event::Resize(..) = event {
            if !self.initialized {
                self.initialized = true;
                self.backend(None)?;
                RECORDING.send(&(self.mode == Mode::Recording))?;
            }
            return Ok(true);
        }
        if let Event::Key(key) = &event
            && key.code == KeyCode::Char('g')
            && key.modifiers == KeyModifiers::CONTROL
            && self.mode != Mode::Downloading
        {
            self.disarm();
            return Ok(true);
        }
        if self.mode == Mode::Ready && self.draft.editing() {
            return Ok(self.draft.edit(event));
        }
        if let Event::Paste(text) = &event
            && self.mode == Mode::Ready
        {
            self.draft.begin();
            self.draft.insert(text);
            return Ok(true);
        }
        let Event::Key(key) = event else {
            return Ok(false);
        };
        if key.kind != crossterm::event::KeyEventKind::Press || !key.modifiers.is_empty() {
            return Ok(false);
        }
        match (self.mode, key.code) {
            (Mode::Setup, KeyCode::Esc) => {
                self.setup = None;
                self.note.clear();
                self.set_mode(Mode::Ready);
            }
            (Mode::Ready | Mode::Setup, KeyCode::Char('b')) => {
                self.backend(Some(self.settings.backend.next()))?;
                if self.mode == Mode::Setup {
                    self.show_setup()?;
                } else {
                    self.note =
                        format!("{} · also used for quick dictation", self.settings.label());
                }
            }
            (Mode::Ready, KeyCode::Char('d')) => self.show_setup()?,
            (Mode::Setup, KeyCode::Enter) if self.setup.as_ref().is_some_and(|s| s.download) => {
                self.task = Some(Task::download(self.settings.clone(), self.callback())?);
                self.note = "Starting download…".into();
                self.set_mode(Mode::Downloading);
            }
            (_, KeyCode::Esc) => {
                self.disarm();
            }
            (Mode::Recording, KeyCode::Char(' ')) => self.stop(),
            (Mode::Ready, KeyCode::Char(' ')) => self.record()?,
            (Mode::Ready, KeyCode::Char('s')) => self.read_input(false)?,
            (Mode::Ready, KeyCode::Tab) => self.read_input(true)?,
            (Mode::Ready, KeyCode::Char('l')) if self.settings.backend == Backend::Whisper => {
                self.language = (self.language + 1) % self.settings.languages.len();
            }
            (Mode::Ready, KeyCode::PageUp) => self.page = self.page.saturating_sub(1),
            (Mode::Ready, KeyCode::PageDown) => self.page = self.page.saturating_add(1),
            (Mode::Ready, KeyCode::Char('e')) => {
                self.note.clear();
                self.draft.begin();
            }
            (Mode::Ready, KeyCode::Enter) => self.publish()?,
            (Mode::Ready, KeyCode::Up | KeyCode::Down) => {
                self.page = 0;
                self.note = self.draft.browse(key.code == KeyCode::Up);
            }
            (Mode::Ready, KeyCode::Char('a')) => {
                self.signals = !self.signals;
                self.note = if self.signals {
                    "Recording signals enabled · Esc disables"
                } else {
                    "Recording signals disabled"
                }
                .into();
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Component for Voice {
    fn snapshot_config(&self) -> serde_json::Value {
        json!({"language": self.settings.languages[self.language]})
    }

    fn restore_config(&mut self, config: &serde_json::Value) {
        self.language = self
            .settings
            .languages
            .iter()
            .position(|language| config["language"] == *language)
            .unwrap_or_default();
    }

    fn ports(&self) -> Ports {
        Ports::new()
            .input(RECORD)
            .input(STOP)
            .input(CANCEL)
            .input(TEXT_INPUT)
            .input(PROMPT)
            .input(LATEST)
            .output(RECORDING)
            .output(PARTIAL)
            .output(TEXT_INPUT)
    }

    fn message(&mut self, msg: &PortMessage) -> bool {
        if !self.signals || self.draft.editing() {
            return false;
        }
        if RECORD.read(msg).ok().flatten().is_some() && self.mode == Mode::Ready {
            if let Err(e) = self.record() {
                self.note = e.to_string();
            }
        } else if STOP.read(msg).ok().flatten().is_some() {
            self.stop();
        } else if CANCEL.read(msg).ok().flatten().is_some() {
            self.cancel();
        } else {
            return false;
        }
        true
    }

    fn disconnected(&mut self, _: &str) -> bool {
        if self.signals {
            self.disarm();
            return true;
        }
        false
    }

    fn event(&mut self, event: Event) -> bool {
        self.handle(event).unwrap_or_else(|e| {
            self.note = e.to_string();
            true
        })
    }

    fn compact(&self) -> Option<String> {
        Some(
            match self.mode {
                Mode::Recording => "● Recording",
                Mode::Transcribing => "Transcribing",
                Mode::Reading => "Reading aloud",
                Mode::Ready | Mode::Setup | Mode::Downloading => return None,
            }
            .into(),
        )
    }

    fn render(&mut self, buf: &mut Buffer) {
        self.draw(buf);
    }
}
