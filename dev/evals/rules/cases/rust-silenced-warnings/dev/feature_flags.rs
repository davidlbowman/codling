use std::env;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Flag {
    NewCheckout,
    DarkMode,
}

impl Flag {
    const ALL: [Self; 2] = [Self::NewCheckout, Self::DarkMode];

    fn variable(self) -> &'static str {
        match self {
            Self::NewCheckout => "FLAG_NEW_CHECKOUT",
            Self::DarkMode => "FLAG_DARK_MODE",
        }
    }
}

#[inline(always)]
#[expect(clippy::inline_always, reason = "measured: the check runs for each cell")]
pub fn is_on(flags: u8, flag: Flag) -> bool {
    flags & (1 << flag as u8) != 0
}

#[cfg_attr(windows, expect(clippy::unnecessary_wraps, reason = "same signature everywhere"))]
pub fn from_environment() -> Option<u8> {
    let on = |flag: &Flag| env::var_os(flag.variable()).is_some_and(|value| value == "1");
    Some(Flag::ALL.into_iter().filter(on).fold(0, |flags, flag| flags | 1 << flag as u8))
}

#[deprecated(since = "2.0.0", note = "ask is_on, and do not silence this warning")]
pub fn dark_mode() -> bool {
    from_environment().is_some_and(|flags| is_on(flags, Flag::DarkMode))
}
