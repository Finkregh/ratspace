//! Shared lock screen for a Wayland client and native display backends.
//! The caller owns the output grab and must keep it until poll returns true.
mod auth;
mod scene;

#[cfg(feature = "wayland")]
pub use scene::preview;
pub use scene::{Animation, LOGO, Scene, Shader};
use std::time::{Duration, Instant};
use xkeysym::Keysym;

pub const FRAME_INTERVAL: Duration = Duration::from_millis(40);
const UNLOCK_DURATION: Duration = Duration::from_millis(320);

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub idle_seconds: u32,
    pub animation: Animation,
    pub shader: Shader,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            idle_seconds: 300,
            animation: Animation::Random,
            shader: Shader::Random,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prompt {
    Hidden,
    Password(usize),
    Checking,
    Rejected,
    Accepted,
}

pub struct Lock {
    started: Instant,
    show: scene::Show,
    prompt: Prompt,
    changed: Instant,
    password: auth::Password,
    pending: Option<std::thread::JoinHandle<bool>>,
}

impl Lock {
    pub fn new(animation: Animation) -> Self {
        Self::with_shader(animation, Shader::Random)
    }

    pub fn with_shader(animation: Animation, shader: Shader) -> Self {
        let started = Instant::now();
        Self {
            started,
            changed: started,
            show: scene::Show::new(animation, shader),
            prompt: Prompt::Hidden,
            password: auth::Password::new(),
            pending: None,
        }
    }

    pub fn clear(&mut self) {
        self.password.clear();
        if matches!(self.prompt, Prompt::Password(_)) {
            self.prompt = Prompt::Hidden;
        }
    }

    /// The display must consume releases too, including after a failed attempt.
    pub fn press(&mut self, sym: Keysym, text: Option<&str>) {
        match self.prompt {
            Prompt::Checking | Prompt::Accepted => return,
            Prompt::Rejected if self.changed.elapsed() < Duration::from_secs(1) => return,
            _ => {}
        }
        match sym {
            Keysym::Escape => return self.clear(),
            Keysym::BackSpace => self.password.pop(),
            Keysym::Return | Keysym::KP_Enter if !self.password.is_empty() => {
                let password = std::mem::replace(&mut self.password, auth::Password::new());
                self.pending = std::thread::Builder::new()
                    .name("spacelock-pam".into())
                    .spawn(move || password.verify())
                    .ok();
                self.prompt = if self.pending.is_some() {
                    Prompt::Checking
                } else {
                    Prompt::Rejected
                };
                self.changed = Instant::now();
                return;
            }
            Keysym::Return | Keysym::KP_Enter => {}
            _ => {
                if let Some(text) = text {
                    for ch in text.chars() {
                        self.password.push(ch);
                    }
                } else if let Some(ch) = sym.key_char().filter(|ch| !ch.is_control()) {
                    self.password.push(ch);
                } else {
                    return;
                }
            }
        }
        self.changed = Instant::now();
        self.prompt = Prompt::Password(self.password.len());
    }

    /// Verification never blocks input, painting or output hotplug.
    pub fn poll(&mut self) -> bool {
        if self.pending.as_ref().is_some_and(|job| job.is_finished()) {
            let passed = self
                .pending
                .take()
                .is_some_and(|job| job.join().unwrap_or(false));
            self.prompt = if passed {
                Prompt::Accepted
            } else {
                Prompt::Rejected
            };
            self.changed = Instant::now();
        }
        let age = self.changed.elapsed();
        match self.prompt {
            Prompt::Accepted => return age >= UNLOCK_DURATION,
            Prompt::Rejected if age >= Duration::from_secs(3) => self.prompt = Prompt::Hidden,
            Prompt::Password(_) if age >= Duration::from_secs(15) => self.clear(),
            _ => {}
        }
        false
    }

    pub fn frame_interval(&self) -> Duration {
        if self.prompt == Prompt::Accepted {
            Duration::from_millis(16)
        } else {
            FRAME_INTERVAL
        }
    }

    pub fn draw(&self, scene: &mut Scene) {
        // Sweep across the last locked frame. No desktop readback or shader work.
        if self.prompt == Prompt::Accepted {
            let progress = self.changed.elapsed().as_secs_f32() / UNLOCK_DURATION.as_secs_f32();
            scene.unlock(progress);
            return;
        }
        scene.draw(
            self.show.frame(self.started.elapsed().as_secs_f32()),
            self.prompt,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typing_and_cancelling_never_unlocks() {
        let mut lock = Lock::new(Animation::Random);
        lock.press(Keysym::Return, None);
        assert!(lock.pending.is_none());
        lock.press(Keysym::a, Some("aü"));
        lock.press(Keysym::BackSpace, None);
        assert_eq!(lock.prompt, Prompt::Password(1));
        lock.press(Keysym::Escape, None);
        assert!(lock.password.is_empty());
        assert!(!lock.poll());
    }

    #[test]
    fn focus_changes_cannot_skip_the_retry_delay() {
        let mut lock = Lock::new(Animation::Warp);
        lock.prompt = Prompt::Rejected;
        lock.clear();
        lock.press(Keysym::a, None);
        assert!(lock.password.is_empty());
        assert_eq!(lock.prompt, Prompt::Rejected);
        lock.changed -= Duration::from_secs(4);
        assert!(!lock.poll());
        assert_eq!(lock.prompt, Prompt::Hidden);
    }

    #[test]
    fn only_a_successful_check_can_unlock() {
        for success in [true, false] {
            let mut lock = Lock::new(Animation::Random);
            lock.pending = Some(std::thread::spawn(move || success));
            lock.prompt = Prompt::Checking;
            while lock.pending.is_some() {
                assert!(!lock.poll());
                std::thread::yield_now();
            }
            assert_eq!(lock.frame_interval() < FRAME_INTERVAL, success);
            lock.press(Keysym::Escape, None);
            assert!(!lock.poll());
            lock.changed -= UNLOCK_DURATION;
            assert_eq!(lock.poll(), success);
        }
    }
}
