//! The two personas of `core.md`, invented, with `PWMARK-` in every name the
//! plugin may keep (R-PW-03).

/// The day every Crosslink scenario is built around.
pub const TODAY: &str = "2026-12-16";

/// A persona's source: the product it is, and the name the user gave it.
pub struct Ticked {
    pub product: &'static str,
    pub name: &'static str,
}

pub struct Persona {
    pub name: &'static str,
    pub sources: &'static [Ticked],
    pub manager: &'static str,
    /// Where codes go: an authenticator's id, or "manager".
    pub codes_to: &'static str,
}

const fn t(product: &'static str, name: &'static str) -> Ticked {
    Ticked { product, name }
}

/// The everyday user, on Windows.
pub const TAMSIN: Persona = Persona {
    name: "Tamsin Vale",
    sources: &[
        t("chrome", "Chrome, home PWMARK-0001"),
        t("chrome", "Chrome, work profile PWMARK-0002"),
        t("edge", "Edge PWMARK-0003"),
        t("android", "Android phone PWMARK-0004"),
        t("google-authenticator", "Google Authenticator PWMARK-0005"),
        t("authy", "Authy PWMARK-0006"),
    ],
    manager: "bitwarden",
    codes_to: "ente-auth",
};

/// The power user, on macOS.
pub const OREN: Persona = Persona {
    name: "Oren Lisk",
    sources: &[
        t("firefox", "Firefox PWMARK-0010"),
        t("brave", "Brave PWMARK-0011"),
        t("safari", "Safari PWMARK-0012"),
        t("apple-passwords", "Apple Passwords PWMARK-0013"),
        t("iphone", "iPhone PWMARK-0014"),
        t(
            "microsoft-authenticator",
            "Microsoft Authenticator PWMARK-0015",
        ),
    ],
    manager: "keepassxc",
    codes_to: "manager",
};
