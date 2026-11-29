//! Which built-in look draws the app (APP-39), and the user's own choices on it
//! (APP-26), on top of Light or Dark and the accent (APP-22): a color scheme,
//! density, font, text size, corners, Reduce motion, and who draws the title
//! bar (APP-39.14). Each is a column of `app_setting`, whose default is the
//! fresh install's. The shell sets each but the title bar as an attribute on
//! the page root, and `tokens.css` swaps values for it; the title bar is read
//! once at launch, when the window is made (D-DS-176).

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::CoreError;
use crate::storage::settings::{get, set, Setting};

/// One APP-26 choice: its column and default, and its value names in order, the default first.
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident, $column:literal, $default:literal, $($variant:ident = $text:literal),+ $(,)?) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            const KEY: Setting = Setting::choice($column, $default);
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
    /// The built-in look: Freeorbit, the app's own and a new install's, or
    /// Breeze, in the style of KDE Plasma (D-DS-164).
    LookName,
    "look_name",
    "'freeorbit'",
    Freeorbit = "freeorbit",
    Breeze = "breeze"
);
choice!(
    /// The Breeze look's greys: Breeze is neutral, Sage is tinted green. The
    /// Freeorbit look has one scheme, Deep orbit, so this waits while it is on.
    Scheme,
    "look_scheme",
    "'breeze'",
    Breeze = "breeze",
    Sage = "sage"
);
choice!(
    /// Compact puts more rows on a screen.
    Density,
    "look_density",
    "'comfortable'",
    Comfortable = "comfortable",
    Compact = "compact"
);
choice!(
    /// The bundled Noto Sans, or the desktop's own font.
    Font,
    "look_font",
    "'noto'",
    Noto = "noto",
    System = "system"
);
choice!(
    /// The text size. Normal is the default.
    TextSize,
    "look_text_size",
    "'normal'",
    Normal = "normal",
    Small = "small",
    Large = "large"
);
choice!(
    /// Corner roundness. Each look's own is the default; it is stored as
    /// 'breeze', its name from before there was a second look (D-DS-165).
    Corners,
    "look_corners",
    "'breeze'",
    Own = "breeze",
    Square = "square",
    Round = "round"
);

choice!(
    /// Reduce motion (APP-26.14): the system's own setting until the user
    /// turns it on or off (D-APP-129).
    Motion,
    "look_motion",
    "'system'",
    System = "system",
    Reduce = "reduce",
    Full = "full"
);

choice!(
    /// Who draws the window's title bar (APP-39.14, D-DS-173): the look, or the
    /// system's frame. The window is made with it at launch, so a change applies
    /// when the app opens again (D-DS-176).
    TitleBar,
    "look_title_bar",
    "'own'",
    Own = "own",
    System = "system"
);

/// Every APP-26 and APP-39 choice together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub name: LookName,
    pub scheme: Scheme,
    pub density: Density,
    pub font: Font,
    pub text_size: TextSize,
    pub corners: Corners,
    pub motion: Motion,
    pub title_bar: TitleBar,
}

/// The saved appearance, or the defaults.
pub fn read(conn: &Connection) -> Result<Look, CoreError> {
    Ok(Look {
        name: LookName::read(conn)?,
        scheme: Scheme::read(conn)?,
        density: Density::read(conn)?,
        font: Font::read(conn)?,
        text_size: TextSize::read(conn)?,
        corners: Corners::read(conn)?,
        motion: Motion::read(conn)?,
        title_bar: TitleBar::read(conn)?,
    })
}

/// Save the appearance.
pub fn write(conn: &Connection, look: &Look) -> Result<(), CoreError> {
    set(conn, LookName::KEY, look.name.name())?;
    set(conn, Scheme::KEY, look.scheme.name())?;
    set(conn, Density::KEY, look.density.name())?;
    set(conn, Font::KEY, look.font.name())?;
    set(conn, TextSize::KEY, look.text_size.name())?;
    set(conn, Corners::KEY, look.corners.name())?;
    set(conn, Motion::KEY, look.motion.name())?;
    set(conn, TitleBar::KEY, look.title_bar.name())
}

/// Every APP-26 and APP-39 key, for a reset to defaults.
pub const KEYS: &[Setting] = &[
    LookName::KEY,
    Scheme::KEY,
    Density::KEY,
    Font::KEY,
    TextSize::KEY,
    Corners::KEY,
    Motion::KEY,
    TitleBar::KEY,
];
