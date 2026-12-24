use crate::creature::Home;
use crate::repo::Repo;
use anyhow::Result;
use codling_core::git;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue, style::Print};
use std::io::{Write, stdout};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const FRAME_TIME: Duration = Duration::from_millis(400);
/// How often to look for changes.
const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// Keeps the codling on screen, and reacts when the code or the commit changes.
pub(crate) fn run(repo: &Repo) -> Result<()> {
    // Fail in the normal terminal, where the message stays visible.
    let home = Home::read(repo)?;
    let updates = look_for_changes(repo.root.clone());
    terminal::enable_raw_mode()?;
    let result = execute!(stdout(), EnterAlternateScreen, cursor::Hide)
        .map_err(Into::into)
        .and_then(|()| animate(home, &updates));
    #[expect(
        clippy::let_underscore_must_use,
        reason = "what went wrong before this matters more"
    )]
    let _ = execute!(stdout(), cursor::Show, LeaveAlternateScreen);
    #[expect(
        clippy::let_underscore_must_use,
        reason = "what went wrong before this matters more"
    )]
    let _ = terminal::disable_raw_mode();
    result
}

fn animate(mut home: Home, updates: &Receiver<Result<Home>>) -> Result<()> {
    let mut problem = None;
    for frame in 0.. {
        match updates.try_iter().last() {
            Some(Ok(new)) => (home, problem) = (new, None),
            // Such as a settings file that is only half typed.
            Some(Err(e)) => problem = Some(format!("{e:#}")),
            None => {}
        }
        // It blinks now and then, and bobs up and down.
        let mut lines = home.draw(usize::from(frame % 9 == 8), true);
        if frame % 4 < 2 {
            lines.insert(0, String::new());
        }
        let footer = problem.as_deref().unwrap_or("q to leave");
        draw(&lines, footer)?;
        if event::poll(FRAME_TIME)? && wants_to_leave(&event::read()?) {
            break;
        }
    }
    Ok(())
}

fn wants_to_leave(event: &Event) -> bool {
    let Event::Key(key) = event else {
        return false;
    };
    let is_interrupt = key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL;
    is_interrupt || matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
}

fn draw(lines: &[String], footer: &str) -> Result<()> {
    let mut out = stdout().lock();
    let (_, height) = terminal::size()?;
    let shown = usize::from(height.saturating_sub(2));
    // Long lines are cut off by the terminal instead of wrapping.
    queue!(out, terminal::DisableLineWrap, cursor::MoveTo(0, 0))?;
    for line in lines.iter().take(shown) {
        queue!(
            out,
            Print(line),
            Clear(ClearType::UntilNewLine),
            Print("\r\n")
        )?;
    }
    queue!(
        out,
        Clear(ClearType::FromCursorDown),
        cursor::MoveTo(0, height.saturating_sub(1)),
        Print(format!("  {footer}")),
        terminal::EnableLineWrap
    )?;
    out.flush()?;
    Ok(())
}

/// Sends a new picture whenever the commit or the files change.
fn look_for_changes(root: PathBuf) -> Receiver<Result<Home>> {
    let (send, updates) = channel();
    std::thread::spawn(move || {
        let mut last = git_state(&root);
        loop {
            std::thread::sleep(POLL_INTERVAL);
            let now = git_state(&root);
            if now == last {
                continue;
            }
            last = now;
            // Opened again, because the settings may have changed too.
            let home = Repo::open(&root).and_then(|repo| Home::read(&repo));
            if send.send(home).is_err() {
                break;
            }
        }
    });
    updates
}

/// Different whenever the commit or the files are.
fn git_state(root: &Path) -> [String; 3] {
    // Optional locks would get in the way of the person using git.
    [
        &["rev-parse", "HEAD"] as &[&str],
        &["--no-optional-locks", "status", "--porcelain", "-b"],
        &["--no-optional-locks", "diff", "HEAD"],
    ]
    .map(|args| git(root, args).unwrap_or_default())
}
