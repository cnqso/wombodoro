//! The `:` prompt: parsing, completion and hints. Running a command is up to the event loop.

use crate::animation::scene_names;

#[derive(Debug, PartialEq)]
pub enum Command {
    Focus(u64),
    Break(u64),
    Long(u64),
    Scene(usize),
    Vol(f32),
    Sfx(f32),
    Task(Option<String>),
    /// Same as pressing this key.
    Key(char),
}

/// Name and what it takes, in the order they are offered.
const COMMANDS: [(&str, &str); 12] = [
    ("scene", "name"), ("focus", "minutes"), ("break", "minutes"), ("long", "minutes"), ("ambiance", "0-100"), ("sfx", "0-100"),
    ("task", "name, or nothing to clear"), ("pause", ""), ("skip", ""), ("reset", ""), ("mute", ""), ("quit", ""),
];

#[derive(Default)]
pub struct Prompt {
    pub text: String,
    pub error: Option<String>,
    /// How far back in the history we are; 0 is the line being typed.
    pub back: usize,
}

fn matching<'a>(options: impl Iterator<Item = &'a str>, typed: &str) -> Vec<&'a str> {
    let typed = typed.to_lowercase();
    options.filter(|o| o.starts_with(&typed)).collect()
}

/// Accepts an exact name or any prefix that fits only one.
fn pick<'a>(options: &[&'a str], typed: &str, kind: &str) -> Result<&'a str, String> {
    let found = matching(options.iter().copied(), typed);
    match found[..] {
        [] => Err(format!("no {kind} called '{typed}'")),
        [only] => Ok(only),
        _ => found.iter().find(|f| **f == typed.to_lowercase()).copied().ok_or_else(|| format!("{}?", found.join(" or "))),
    }
}

/// Other names people reach for, on top of the ones offered.
fn alias(name: &str) -> &str {
    let name_lower = name.to_lowercase();
    if ["volume", "ambience"].iter().any(|a| a.starts_with(&name_lower)) && !"ambiance".starts_with(&name_lower) { "ambiance" } else { name }
}

/// `Ok(None)` for an empty line.
pub fn parse(line: &str) -> Result<Option<Command>, String> {
    let line = line.trim();
    if line.is_empty() { return Ok(None); }
    let (name, arg) = line.split_once(' ').map_or((line, ""), |(n, a)| (n, a.trim()));
    let name = pick(&COMMANDS.map(|c| c.0), alias(name), "command")?;
    let minutes = || match arg.parse::<u64>() {
        Ok(n) if (1..=1439).contains(&n) => Ok(n),
        _ => Err(format!("{name} needs a number of minutes")),
    };
    let percent = || match arg.trim_end_matches('%').parse::<u8>() {
        Ok(n) if n <= 100 => Ok(n as f32 / 100.0),
        _ => Err(format!("{name} needs a number from 0 to 100")),
    };
    Ok(Some(match name {
        "scene" if arg.is_empty() => return Err("which scene?".into()),
        "scene" => {
            let names = scene_names();
            let scene = pick(&names, arg, "scene")?;
            Command::Scene(names.iter().position(|n| *n == scene).unwrap_or(0))
        }
        "focus" => Command::Focus(minutes()?),
        "break" => Command::Break(minutes()?),
        "long" => Command::Long(minutes()?),
        "ambiance" => Command::Vol(percent()?),
        "sfx" => Command::Sfx(percent()?),
        "task" => Command::Task((!arg.is_empty()).then(|| arg.to_string())),
        "pause" => Command::Key(' '),
        "skip" => Command::Key('n'),
        "reset" => Command::Key('r'),
        "mute" => Command::Key('m'),
        _ => Command::Key('q'),
    }))
}

/// What Tab turns the line into: as much as the matches agree on, else the first match.
pub fn complete(line: &str) -> Option<String> {
    let (start, typed, found) = match line.split_once(' ') {
        None => ("", line, matching(COMMANDS.iter().map(|c| c.0), line)),
        Some((name, arg)) if !name.is_empty() && "scene".starts_with(name) => ("scene ", arg, matching(scene_names().into_iter(), arg)),
        _ => return None,
    };
    let first = *found.first()?;
    let shared = (0..=first.len()).rev().find(|n| found.iter().all(|f| f.starts_with(&first[..*n]))).unwrap_or(0);
    let word = if shared > typed.len() { &first[..shared] } else { first };
    let takes_more = start.is_empty() && COMMANDS.iter().any(|(n, arg)| *n == word && !arg.is_empty());
    Some(format!("{start}{word}{}", if takes_more { " " } else { "" }))
}

/// Dim text after the cursor: what could come next.
pub fn hint(line: &str) -> String {
    match line.split_once(' ') {
        None => matching(COMMANDS.iter().map(|c| c.0), line).join("  "),
        Some((name, arg)) => match pick(&COMMANDS.map(|c| c.0), alias(name), "command") {
            Ok("scene") => matching(scene_names().into_iter(), arg).join("  "),
            Ok(name) if arg.is_empty() => COMMANDS.iter().find(|c| c.0 == name).map_or("", |c| c.1).to_string(),
            _ => String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_names_and_prefixes() {
        assert_eq!(parse("scene aurora"), Ok(Some(Command::Scene(5))));
        assert_eq!(parse("sc au"), Ok(Some(Command::Scene(5))));
        assert_eq!(parse("focus 50"), Ok(Some(Command::Focus(50))));
        for line in ["ambiance 40", "ambience 40", "amb 40", "vol 40%", "volume 40"] { assert_eq!(parse(line), Ok(Some(Command::Vol(0.4))), "{line}"); }
        assert_eq!(parse("ambiance 0"), Ok(Some(Command::Vol(0.0))));
        assert_eq!(parse("task write the report"), Ok(Some(Command::Task(Some("write the report".into())))));
        assert_eq!(parse("task"), Ok(Some(Command::Task(None))));
        assert_eq!(parse("q"), Ok(Some(Command::Key('q'))));
        assert_eq!(parse("  "), Ok(None));
    }

    #[test]
    fn explains_mistakes() {
        for bad in ["dance", "scene", "scene moon", "focus", "focus 0", "focus soon", "vol 400", "s"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert_eq!(parse("s"), Err("scene or sfx or skip?".into()));
    }

    #[test]
    fn tab_completes() {
        assert_eq!(complete("sc"), Some("scene ".into()));
        assert_eq!(complete("p"), Some("pause".into()));
        assert_eq!(complete("sc la"), Some("scene lanterns".into()));
        assert_eq!(complete("scene "), Some("scene waves".into()));
        assert_eq!(complete("focus 5"), None);
        assert_eq!(complete("zzz"), None);
    }
}
