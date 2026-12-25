//! Standards that come with Codling, to copy into a codebase. They have opinions,
//! but they are only a start: what matters most is what a team decides for itself.
//!
//! `<home>` stands for the one place that may do a job. `onboard.rs` fills it in.

/// Names and contents, by name.
pub const LIBRARY: [(&str, &str); 59] = [
    (
        "python-background",
        include_str!("library/python-background.toml"),
    ),
    (
        "python-catch-all",
        include_str!("library/python-catch-all.toml"),
    ),
    ("python-clock", include_str!("library/python-clock.toml")),
    (
        "python-database",
        include_str!("library/python-database.toml"),
    ),
    (
        "python-dropped-errors",
        include_str!("library/python-dropped-errors.toml"),
    ),
    (
        "python-environment",
        include_str!("library/python-environment.toml"),
    ),
    (
        "python-error-cause",
        include_str!("library/python-error-cause.toml"),
    ),
    ("python-files", include_str!("library/python-files.toml")),
    ("python-http", include_str!("library/python-http.toml")),
    (
        "python-naive-times",
        include_str!("library/python-naive-times.toml"),
    ),
    (
        "python-printing",
        include_str!("library/python-printing.toml"),
    ),
    (
        "python-processes",
        include_str!("library/python-processes.toml"),
    ),
    ("python-random", include_str!("library/python-random.toml")),
    (
        "python-silenced-warnings",
        include_str!("library/python-silenced-warnings.toml"),
    ),
    (
        "python-untyped",
        include_str!("library/python-untyped.toml"),
    ),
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
    ("rust-clock", include_str!("library/rust-clock.toml")),
    ("rust-database", include_str!("library/rust-database.toml")),
    (
        "rust-dropped-errors",
        include_str!("library/rust-dropped-errors.toml"),
    ),
    (
        "rust-environment",
        include_str!("library/rust-environment.toml"),
    ),
    ("rust-exit", include_str!("library/rust-exit.toml")),
    (
        "rust-explained-exceptions",
        include_str!("library/rust-explained-exceptions.toml"),
    ),
    ("rust-files", include_str!("library/rust-files.toml")),
    ("rust-http", include_str!("library/rust-http.toml")),
    ("rust-locks", include_str!("library/rust-locks.toml")),
    (
        "rust-needless-copies",
        include_str!("library/rust-needless-copies.toml"),
    ),
    (
        "rust-needless-work",
        include_str!("library/rust-needless-work.toml"),
    ),
    ("rust-printing", include_str!("library/rust-printing.toml")),
    (
        "rust-private-by-default",
        include_str!("library/rust-private-by-default.toml"),
    ),
    (
        "rust-processes",
        include_str!("library/rust-processes.toml"),
    ),
    ("rust-random", include_str!("library/rust-random.toml")),
    (
        "rust-same-order",
        include_str!("library/rust-same-order.toml"),
    ),
    (
        "rust-shared-data",
        include_str!("library/rust-shared-data.toml"),
    ),
    (
        "rust-silenced-warnings",
        include_str!("library/rust-silenced-warnings.toml"),
    ),
    (
        "rust-string-errors",
        include_str!("library/rust-string-errors.toml"),
    ),
    (
        "rust-unfinished",
        include_str!("library/rust-unfinished.toml"),
    ),
    ("rust-unsafe", include_str!("library/rust-unsafe.toml")),
    ("rust-unwrap", include_str!("library/rust-unwrap.toml")),
    (
        "typescript-any",
        include_str!("library/typescript-any.toml"),
    ),
    (
        "typescript-barrel-files",
        include_str!("library/typescript-barrel-files.toml"),
    ),
    (
        "typescript-clock",
        include_str!("library/typescript-clock.toml"),
    ),
    (
        "typescript-database",
        include_str!("library/typescript-database.toml"),
    ),
    (
        "typescript-double-cast",
        include_str!("library/typescript-double-cast.toml"),
    ),
    (
        "typescript-environment",
        include_str!("library/typescript-environment.toml"),
    ),
    (
        "typescript-exit",
        include_str!("library/typescript-exit.toml"),
    ),
    (
        "typescript-files",
        include_str!("library/typescript-files.toml"),
    ),
    (
        "typescript-focused-tests",
        include_str!("library/typescript-focused-tests.toml"),
    ),
    (
        "typescript-http",
        include_str!("library/typescript-http.toml"),
    ),
    (
        "typescript-node-imports",
        include_str!("library/typescript-node-imports.toml"),
    ),
    (
        "typescript-printing",
        include_str!("library/typescript-printing.toml"),
    ),
    (
        "typescript-processes",
        include_str!("library/typescript-processes.toml"),
    ),
    (
        "typescript-random",
        include_str!("library/typescript-random.toml"),
    ),
    (
        "typescript-silenced-error",
        include_str!("library/typescript-silenced-error.toml"),
    ),
    (
        "typescript-throws-errors",
        include_str!("library/typescript-throws-errors.toml"),
    ),
    (
        "typescript-type-imports",
        include_str!("library/typescript-type-imports.toml"),
    ),
];
