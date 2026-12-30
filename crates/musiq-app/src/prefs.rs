//! UI settings (docs/pages.md §19): theme, animation, gapless, crossfade, ReplayGain, audio output device and equalizer. Kept apart from the core's
//! postcard files: adding a field there would turn the library into `.bak`.

use std::path::{Path, PathBuf};

use cpui::Appearance;
use musiq_core::api::{EQ_MAX_DB, OutputDevice, ReplayGain};

use crate::i18n;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// The OS light/dark mode.
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn appearance(self) -> Appearance {
        match self {
            ThemeMode::System => Appearance::System,
            ThemeMode::Light => Appearance::Light,
            ThemeMode::Dark => Appearance::Dark,
        }
    }

    fn name(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
}

/// Equalizer presets: message id of the name and the dB of each band.
pub const EQ_PRESETS: [(&str, [i8; 10]); 8] = [
    ("eq-flat", [0; 10]),
    ("eq-bass", [6, 5, 4, 2, 0, 0, 0, 0, 0, 0]),
    ("eq-treble", [0, 0, 0, 0, 0, 1, 2, 4, 5, 6]),
    ("eq-vocal", [-2, -2, -1, 1, 3, 4, 3, 1, 0, -1]),
    ("eq-rock", [4, 3, 2, 0, -1, -1, 1, 2, 3, 4]),
    ("eq-pop", [-1, 0, 2, 3, 4, 3, 1, 0, -1, -1]),
    ("eq-classical", [4, 3, 2, 1, 0, 0, 0, 1, 2, 3]),
    ("eq-jazz", [3, 2, 1, 2, -1, -1, 0, 1, 2, 3]),
];

/// Crossfade durations selectable in Settings, in seconds; 0 = off.
pub const CROSSFADES: [u8; 5] = [0, 3, 6, 9, 12];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefs {
    pub theme: ThemeMode,
    /// If animation is disabled in the OS, there is no motion even when this is on.
    pub animations: bool,
    /// No gap between tracks; has no effect while crossfade is on.
    pub gapless: bool,
    /// One of `CROSSFADES`.
    pub crossfade: u8,
    pub replay_gain: ReplayGain,
    /// Audio output; `None` = system default. The name is shown while the device is
    /// not connected.
    pub device: Option<OutputDevice>,
    pub equalizer: bool,
    /// Kept even when switched off.
    pub bands: [i8; 10],
    /// The "Now playing" panel on the right.
    pub panel: bool,
    /// Tag of the interface language; `None` = the system's.
    pub language: Option<&'static str>,
    /// Folder of downloaded music; `None` = `MusiQ` in the Music folder.
    pub download_dir: Option<PathBuf>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeMode::default(),
            animations: true,
            gapless: true,
            crossfade: 0,
            replay_gain: ReplayGain::Off,
            device: None,
            equalizer: false,
            bands: [0; 10],
            panel: true,
            language: None,
            download_dir: None,
        }
    }
}

impl Prefs {
    /// If the file is missing or a line is not recognised, the default value stays.
    pub fn load(path: &Path) -> Self {
        let mut prefs = Self::default();
        let mut device_name = None;
        for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
            match line.split_once('=') {
                Some(("theme", "light")) => prefs.theme = ThemeMode::Light,
                Some(("theme", "dark")) => prefs.theme = ThemeMode::Dark,
                Some(("animations", "off")) => prefs.animations = false,
                Some(("gapless", "off")) => prefs.gapless = false,
                Some(("replaygain", "track")) => prefs.replay_gain = ReplayGain::Track,
                Some(("replaygain", "album")) => prefs.replay_gain = ReplayGain::Album,
                Some(("crossfade", seconds)) => {
                    if let Ok(seconds) = seconds.parse()
                        && CROSSFADES.contains(&seconds)
                    {
                        prefs.crossfade = seconds;
                    }
                }
                Some(("device", id)) if !id.is_empty() => {
                    prefs.device = Some(OutputDevice {
                        id: id.to_owned(),
                        name: String::new(),
                    });
                }
                Some(("equalizer", "on")) => prefs.equalizer = true,
                Some(("panel", "off")) => prefs.panel = false,
                Some(("language", tag)) => prefs.language = i18n::known(tag),
                Some(("download_dir", dir)) if Path::new(dir).is_absolute() => {
                    prefs.download_dir = Some(dir.into());
                }
                Some(("bands", values)) => {
                    let values: Option<Vec<i8>> = values
                        .split(',')
                        .map(|v| {
                            let v = v.parse().ok()?;
                            (-EQ_MAX_DB..=EQ_MAX_DB).contains(&v).then_some(v)
                        })
                        .collect();
                    if let Some(bands) = values.and_then(|v| v.try_into().ok()) {
                        prefs.bands = bands;
                    }
                }
                Some(("device_name", name)) => device_name = Some(name.to_owned()),
                _ => {}
            }
        }
        if let Some(device) = &mut prefs.device {
            device.name = device_name.unwrap_or_else(|| device.id.clone());
        }
        prefs
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let animations = if self.animations { "on" } else { "off" };
        let gapless = if self.gapless { "on" } else { "off" };
        let replay_gain = match self.replay_gain {
            ReplayGain::Off => "off",
            ReplayGain::Track => "track",
            ReplayGain::Album => "album",
        };
        let mut text = format!(
            "theme={}\nanimations={animations}\ngapless={gapless}\ncrossfade={}\nreplaygain={replay_gain}\n",
            self.theme.name(),
            self.crossfade
        );
        let equalizer = if self.equalizer { "on" } else { "off" };
        let bands = self.bands.map(|b| b.to_string()).join(",");
        text.push_str(&format!("equalizer={equalizer}\nbands={bands}\n"));
        let panel = if self.panel { "on" } else { "off" };
        text.push_str(&format!("panel={panel}\n"));
        if let Some(language) = self.language {
            text.push_str(&format!("language={language}\n"));
        }
        // A path that is not UTF-8 is not kept.
        if let Some(dir) = self.download_dir.as_deref().and_then(Path::to_str) {
            text.push_str(&format!("download_dir={dir}\n"));
        }
        if let Some(device) = &self.device {
            let name = device.name.replace(['\r', '\n'], " ");
            text.push_str(&format!("device={}\ndevice_name={name}\n", device.id));
        }
        std::fs::write(path, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_survive_a_restart_and_a_broken_file() {
        let dir = std::env::temp_dir().join(format!("musiq-prefs-{}", std::process::id()));
        let path = dir.join("ui.conf");
        assert_eq!(Prefs::load(&path), Prefs::default());
        for theme in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
            for animations in [true, false] {
                let prefs = Prefs {
                    theme,
                    animations,
                    gapless: !animations,
                    crossfade: if animations { 0 } else { 6 },
                    replay_gain: if animations {
                        ReplayGain::Track
                    } else {
                        ReplayGain::Album
                    },
                    equalizer: animations,
                    bands: [-12, -3, 0, 1, 2, 3, 4, 5, 6, 12],
                    panel: animations,
                    language: animations.then_some("zh-TW"),
                    download_dir: animations.then(|| std::env::temp_dir().join("ə = b")),
                    device: animations.then(|| OutputDevice {
                        id: "alsa:hw:CARD=PCH,DEV=0".into(),
                        name: "DAC = 24 bit".into(),
                    }),
                };
                prefs.save(&path).unwrap();
                assert_eq!(Prefs::load(&path), prefs);
            }
        }
        for broken in ["bands=1,2,3", "bands=0,0,0,0,0,0,0,0,0,99", "bands=a"] {
            std::fs::write(&path, broken).unwrap();
            assert_eq!(Prefs::load(&path), Prefs::default(), "{broken}");
        }
        std::fs::write(&path, b"theme=purple\n\xff").unwrap();
        assert_eq!(Prefs::load(&path), Prefs::default());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
