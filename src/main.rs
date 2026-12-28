//! git-bots draws the coding agents that work on a GitHub account's pull requests as pixel-art
//! pets strolling along a band, a looping GIF for a profile README. Merged pull requests feed
//! them: the more an agent has had, the closer a friend it is.

mod acts;
mod agents;
mod band;
mod canvas;
mod collect;
mod edge;
mod label;
mod plan;
mod scenes;
mod sprites;

use edge::{EDGES, Edge};
use scenes::{HEIGHTS, Height, Scene};
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Exit status for a command line that makes no sense, as in most command-line tools.
const USAGE_ERROR: u8 = 2;
/// The files a drawing leaves in its folder.
const GIF_FILE: &str = "bots.gif";
const STATS_FILE: &str = "bots.json";

/// What the command line asks for.
struct Options {
    /// The account to read, or `None` to draw again what `STATS_FILE` holds.
    login: Option<String>,
    /// The folder that receives the files.
    out: PathBuf,
    /// The agents to draw, as `agents::choose` reads them.
    agents: String,
    /// Which turn of the scenes this is.
    turn: u64,
    /// How much of the scene shows.
    height: Height,
    /// How the scene ends.
    edge: Edge,
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|arg| arg.to_str()) {
        Some("--help" | "-h") => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Some("--version" | "-V") => {
            println!("git-bots {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let Some(options) = parse(&args) else {
        eprintln!("{}", usage());
        return ExitCode::from(USAGE_ERROR);
    };
    match run(&options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("git-bots: {error}");
            ExitCode::FAILURE
        }
    }
}

/// What `--help` prints.
fn usage() -> String {
    format!(
        "usage: git-bots [LOGIN] --output-dir DIR [--agents LIST] [--turn N]\n\
         {indent}[--height HEIGHT] [--edge EDGE]\n\n\
         Reads the public pull requests LOGIN opened since {since} through the GitHub CLI, finds\n\
         the coding agents that signed them, and writes DIR/{GIF_FILE}, the agents strolling along\n\
         a band {width} pixels wide, and DIR/{STATS_FILE}, how often each signed. Prints that as a table.\n\
         Without LOGIN it draws again from DIR/{STATS_FILE}, reading nothing from the network.\n\n\
         LIST names up to {most} agents, separated by commas. auto, the default, stands for the ones\n\
         found, so \"auto, codex\" adds Codex to them. N, 0 by default, turns the scene: meadow,\n\
         blossom, beach, snow, crypt, and meadow again.\n\n\
         Agents: {known}\n\n\
         Heights, how much of the scene shows: {heights}\n\
         Edges, how the scene ends: {edges}",
        since = &agents::SINCE[..4],
        width = band::WIDTH,
        indent = " ".repeat(16),
        most = band::MAX_PETS,
        heights = HEIGHTS.map(|(name, _)| name).join(", "),
        edges = EDGES.map(|(name, _)| name).join(", "),
        known = agents::AGENTS.each_ref().map(|agent| agent.id).join(", "),
    )
}

/// Reads the command line: one login at most, before the options, and each option at most once.
/// `None` for anything else.
fn parse(args: &[OsString]) -> Option<Options> {
    let is_login = |arg: &&OsString| !arg.is_empty() && !arg.to_string_lossy().starts_with('-');
    let login = args.first().filter(is_login);
    let (mut out, mut agents, mut turn) = (None, None, None);
    let (mut height, mut edge) = (None, None);
    for pair in args[usize::from(login.is_some())..].chunks(2) {
        let [flag, value] = pair else {
            return None;
        };
        match flag.to_str()? {
            "--output-dir" if out.is_none() && !value.is_empty() => {
                out = Some(PathBuf::from(value));
            }
            "--agents" if agents.is_none() => agents = Some(value.to_str()?.to_owned()),
            "--turn" if turn.is_none() => turn = Some(value.to_str()?.parse().ok()?),
            "--height" if height.is_none() => height = Some(named(&HEIGHTS, value)?),
            "--edge" if edge.is_none() => edge = Some(named(&EDGES, value)?),
            _ => return None,
        }
    }
    Some(Options {
        login: match login {
            Some(login) => Some(login.to_str()?.to_owned()),
            None => None,
        },
        out: out?,
        agents: agents.unwrap_or_else(|| agents::AUTO.to_owned()),
        turn: turn.unwrap_or(0),
        height: height.unwrap_or(HEIGHTS[0].1),
        edge: edge.unwrap_or(EDGES[0].1),
    })
}

/// What a list of choices holds under that name.
fn named<T: Copy>(choices: &[(&str, T)], name: &OsString) -> Option<T> {
    let found = choices.iter().find(|(known, _)| name == known);
    found.map(|&(_, choice)| choice)
}

/// Reads the statistic, writes it, and draws the agents. Finding none is not an error, so that a
/// daily workflow goes on; it leaves an earlier GIF alone.
fn run(options: &Options) -> Result<(), Box<dyn Error>> {
    // A misspelled agent is reported before anything is read or written.
    agents::choose(&options.agents, &agents::Stats::default())?;
    let stats = match &options.login {
        Some(login) => {
            let stats = collect::collect(login)?;
            let json = serde_json::to_string_pretty(&stats)? + "\n";
            replace_file(&options.out, STATS_FILE, json.as_bytes())?;
            stats
        }
        None => read_stats(&options.out.join(STATS_FILE))?,
    };
    println!("{}", stats.report());
    let pets = agents::choose(&options.agents, &stats)?;
    if pets.is_empty() {
        eprintln!("no coding agent to draw; name some, as in --agents claude,codex");
        return Ok(());
    }
    if pets.len() > band::MAX_PETS {
        eprintln!(
            "the band holds {} agents; the others stay home",
            band::MAX_PETS
        );
    }
    let scene = Scene::of_turn(options.turn);
    let band = band::Band::new(pets, scene, options.height, options.edge);
    replace_file(&options.out, GIF_FILE, &band::encode(&band)?)
}

/// Reads a statistic an earlier run wrote.
fn read_stats(path: &Path) -> Result<agents::Stats, Box<dyn Error>> {
    let text = fs::read_to_string(path);
    let text = text.map_err(|e| format!("cannot read {}: {e}; give a LOGIN", path.display()))?;
    let stats = serde_json::from_str(&text);
    Ok(stats.map_err(|e| format!("{} is not a statistic: {e}", path.display()))?)
}

/// Writes `out/name`, replacing the file only once the new one is written in full.
fn replace_file(out: &Path, name: &str, contents: &[u8]) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let (partial, dest) = (out.join(format!(".{name}.tmp")), out.join(name));
    fs::write(&partial, contents)
        .map_err(|e| format!("cannot write {}: {e}", partial.display()))?;
    fs::rename(&partial, &dest).map_err(|e| {
        // The partial file is ours and useless now; failing to remove it changes nothing.
        let _ = fs::remove_file(&partial);
        format!("cannot replace {}: {e}", dest.display())
    })?;
    eprintln!("wrote {}", dest.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Option<Options> {
        parse(&line.split(' ').map(OsString::from).collect::<Vec<_>>())
    }

    #[test]
    fn options_come_in_any_order_and_have_defaults() {
        let options = parsed(
            "someone --turn 7 --height tall --edge mist --agents auto,codex --output-dir bots",
        )
        .unwrap();
        assert_eq!(options.login.as_deref(), Some("someone"));
        assert_eq!((options.out.to_str(), options.turn), (Some("bots"), 7));
        assert_eq!(options.agents, "auto,codex");
        assert_eq!((options.height, options.edge), (Height::Tall, Edge::Mist));
        let options = parsed("--output-dir bots").unwrap();
        assert_eq!((options.login, options.turn), (None, 0));
        assert_eq!(options.agents, agents::AUTO);
        assert_eq!(
            (options.height, options.edge),
            (Height::Medium, Edge::Clean)
        );
    }

    #[test]
    fn a_command_line_that_makes_no_sense_is_refused() {
        for line in [
            "someone",
            "someone --output-dir",
            "someone --output-dir a --output-dir b",
            "someone --output-dir a --turn -1",
            "someone else --output-dir a",
            "--output-dir a --scene night",
            "--output-dir a --edge round",
            "--output-dir a --height 144",
        ] {
            assert!(parsed(line).is_none(), "{line}");
        }
    }
}
