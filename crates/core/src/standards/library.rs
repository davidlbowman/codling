//! Standards that come with Codling, to copy into a codebase. They are only a
//! start: what matters most is what a team decides for itself.

/// Names and contents, by name.
pub const LIBRARY: [(&str, &str); 8] = [
    (
        "react-component-in-component",
        include_str!("library/react-component-in-component.toml"),
    ),
    (
        "react-fetch-in-effect",
        include_str!("library/react-fetch-in-effect.toml"),
    ),
    (
        "react-many-effects",
        include_str!("library/react-many-effects.toml"),
    ),
    (
        "react-many-states",
        include_str!("library/react-many-states.toml"),
    ),
    (
        "react-raw-html",
        include_str!("library/react-raw-html.toml"),
    ),
    (
        "typescript-any",
        include_str!("library/typescript-any.toml"),
    ),
    (
        "typescript-double-cast",
        include_str!("library/typescript-double-cast.toml"),
    ),
    (
        "typescript-silenced-error",
        include_str!("library/typescript-silenced-error.toml"),
    ),
];
