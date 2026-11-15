//! The user's own look (APP-26), on top of Light or Dark and the accent
//! (APP-22): a color scheme, density, font, text size, and corners. Each is
//! a settings row, and a missing row is the default. The shell sets each one
//! as an attribute on the page root, and `tokens.css` swaps values for it.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::app::settings::{get, set};
use crate::error::CoreError;

/// One APP-26 choice: its settings key, and its value names in order, the default first.
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident, $key:literal, $($variant:ident = $text:literal),+ $(,)?) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            const KEY: &'static str = $key;
            const ALL: &'static [($name, &'static str)] = &[$(($name::$variant, $text)),+];

            pub fn name(self) -> &'static str {
                Self::ALL.iter().find(|(v, _)| *v == self).map(|(_, t)| *t).unwrap_or("")
            }

            fn read(conn: &Connection) -> Result<Self, CoreError> {
                let stored = get(conn, Self::KEY)?;
                Ok(Self::ALL
                    .iter()
                    .find(|(_, text)| stored.as_deref() == Some(*text))
                    .map(|(v, _)| *v)
                    .unwrap_or(Self::ALL[0].0))
            }
        }
    };
}

choice!(
    /// The greys behind everything. Breeze is neutral, Sage is tinted green.
    Scheme,
    "scheme",
    Breeze = "breeze",
    Sage = "sage"
);
choice!(
    /// Compact puts more rows on a screen.
    Density,
    "density",
    Comfortable = "comfortable",
    Compact = "compact"
);
choice!(
    /// The bundled Noto Sans, or the desktop's own font.
    Font,
    "font",
    Noto = "noto",
    System = "system"
);
choice!(
    /// The text size. Normal is the default.
    TextSize,
    "text_size",
    Normal = "normal",
    Small = "small",
    Large = "large"
);
choice!(
    /// Corner roundness. Breeze is the default.
    Corners,
    "corners",
    Breeze = "breeze",
    Square = "square",
    Round = "round"
);

/// Every APP-26 choice together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub scheme: Scheme,
    pub density: Density,
    pub font: Font,
    pub text_size: TextSize,
    pub corners: Corners,
}

/// The saved appearance, or the defaults.
pub fn read(conn: &Connection) -> Result<Look, CoreError> {
    Ok(Look {
        scheme: Scheme::read(conn)?,
        density: Density::read(conn)?,
        font: Font::read(conn)?,
        text_size: TextSize::read(conn)?,
        corners: Corners::read(conn)?,
    })
}

/// Save the appearance.
pub fn write(conn: &Connection, look: &Look) -> Result<(), CoreError> {
    set(conn, Scheme::KEY, look.scheme.name())?;
    set(conn, Density::KEY, look.density.name())?;
    set(conn, Font::KEY, look.font.name())?;
    set(conn, TextSize::KEY, look.text_size.name())?;
    set(conn, Corners::KEY, look.corners.name())
}

/// Every APP-26 key, for a reset to defaults.
pub const KEYS: &[&str] = &[
    Scheme::KEY,
    Density::KEY,
    Font::KEY,
    TextSize::KEY,
    Corners::KEY,
];
