//! The same program and scene order drive all screens and the terminal preview.
macro_rules! choices {
    ($name:ident, $($variant:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, serde::Deserialize, PartialEq, Eq)]
        #[cfg_attr(feature = "wayland", derive(clap::ValueEnum))]
        #[serde(rename_all = "lowercase")]
        #[repr(u32)]
        pub enum $name {
            #[default]
            Random,
            $($variant,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            fn playlist(self) -> Vec<Self> {
                if self != Self::Random { return vec![self]; }
                let mut all = Self::ALL.to_vec();
                fastrand::shuffle(&mut all);
                all
            }
        }
    };
}

choices!(
    Animation,
    Warp,
    Aurora,
    Rain,
    Stars,
    Grid,
    Rays,
    Julia,
    Mandelbrot,
    Ship,
    Newton,
    Kaleidoscope,
    Tunnel,
    Mandelbulb,
    Menger,
    Terrain,
    Metaballs,
    Voronoi,
    Marble,
    Apollonian,
    Kleinian,
    Hyperbolic,
    Complex,
    Mandelbox,
    Kifs
);
choices!(
    Shader, Flow, Plasma, Pulse, Sheen, Rainbow, Scanline, Chrome, Holo, Fire, Stripes, Marble,
    Lava, Gold, Glitter
);

impl Animation {
    pub(super) fn software(self) -> Self {
        match self {
            Self::Aurora
            | Self::Marble
            | Self::Terrain
            | Self::Metaballs
            | Self::Julia
            | Self::Mandelbrot => Self::Aurora,
            Self::Stars | Self::Grid | Self::Rays | Self::Voronoi | Self::Newton | Self::Menger => {
                Self::Stars
            }
            Self::Rain | Self::Complex | Self::Kifs | Self::Ship | Self::Kleinian => Self::Rain,
            _ => Self::Warp,
        }
    }
}

pub(crate) struct Show {
    scenes: Vec<Animation>,
    inks: Vec<Shader>,
}

#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub scene: Animation,
    pub ink: Shader,
    pub time: f32,
    pub elapsed: f32,
    pub fade: f32,
    pub ink_fade: f32,
}

impl Frame {
    // Adapted from ratatui-showcase's art.wgsl (MIT, see shaders/LICENSE).
    // Move the lettering as a whole or by column. The prompt stays fixed.
    pub fn motion(self, column: f32) -> (f32, f32) {
        use Animation::*;
        let t = self.time;
        let x = column - 0.5;
        let (dx, dy) = match self.scene {
            Aurora | Marble | Terrain | Hyperbolic | Kleinian => {
                (0., (column * 5.65 - t * 1.8).sin() * 6.)
            }
            Tunnel | Warp | Mandelbrot | Mandelbox | Julia => (x * 17. * (t * 1.5).sin(), 0.),
            Grid | Ship | Menger | Kifs | Complex => (0., x * 21. * (t * 0.8).sin()),
            Metaballs | Rain | Newton | Voronoi => {
                (0., 4. - 10. * (t * 2.4 - column * 5.).sin().abs())
            }
            _ => (0., (t * 1.2).sin() * 4.),
        };
        (dx * self.fade, dy * self.fade)
    }
}

impl Show {
    pub fn new(animation: Animation, shader: Shader) -> Self {
        Self {
            scenes: animation.playlist(),
            inks: shader.playlist(),
        }
    }

    pub fn frame(&self, time: f32) -> Frame {
        const HOLD: f32 = 15.;
        let index = (time / HOLD) as usize;
        let elapsed = time % HOLD;
        let rotate = self.scenes.len() > 1;
        let transition = (elapsed.min(HOLD - elapsed) * 2.).clamp(0., 1.);
        Frame {
            scene: self.scenes[index % self.scenes.len()],
            ink: self.inks[index % self.inks.len()],
            time,
            elapsed: if rotate { elapsed } else { time },
            fade: if rotate { transition } else { 1. },
            ink_fade: if rotate || self.inks.len() > 1 {
                transition
            } else {
                1.
            },
        }
    }
}

#[test]
fn no_repeats_until_each_backdrop_has_played() {
    let show = Show::new(Animation::Random, Shader::Holo);
    for &scene in Animation::ALL {
        assert_eq!(show.scenes.iter().filter(|&&s| s == scene).count(), 1);
    }
    assert_eq!(show.frame(17.).ink, Shader::Holo);
    assert_ne!(show.frame(13.).scene, show.frame(17.).scene);
    let pinned = Show::new(Animation::Menger, Shader::Random);
    assert_eq!(pinned.frame(15.).fade, 1.);
    assert_eq!(pinned.frame(125.).scene, Animation::Menger);
}
