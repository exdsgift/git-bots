//! The coding agents: their names and looks, how each signs its work, and how often an account's
//! pull requests carry those signatures. An agent counts only where it signed: a pull request that
//! merely mentions Codex was not made with it.

use crate::acts::Act;
use crate::sprites::{self, Look};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// Pull requests opened before this day are not read: none of the agents signed its work yet.
pub const SINCE: &str = "2023-01-01";
/// In a list of agents, stands for the ones found in the pull requests.
pub const AUTO: &str = "auto";

/// A coding agent this version can draw.
pub struct Agent {
    /// What it is called in lists and snapshots: lowercase, without spaces.
    pub id: &'static str,
    /// The name drawn over its head.
    pub name: &'static str,
    /// How it is drawn.
    pub look: &'static Look,
    /// Lowercase texts it leaves in a pull request's description or commit messages: the address
    /// of its co-author trailer, or the link it adds.
    signs: &'static [&'static str],
    /// The start of the names it gives its branches, or empty when it has no habit.
    branch: &'static str,
    /// The accounts it reviews pull requests from, lowercase.
    bots: &'static [&'static str],
}

/// Shortens the table below.
const fn agent(
    (id, name, look): (&'static str, &'static str, &'static Look),
    signs: &'static [&'static str],
    branch: &'static str,
    bots: &'static [&'static str],
) -> Agent {
    Agent {
        id,
        name,
        look,
        signs,
        branch,
        bots,
    }
}

/// Every agent. Those without a signature leave no trace that tells them apart, so they show only
/// when a list names them.
pub static AGENTS: [Agent; 27] = [
    agent(
        ("claude", "Claude", &sprites::CLAUDE),
        &[
            "noreply@anthropic.com",
            "generated with [claude code]",
            "claude.ai/code/session",
        ],
        "claude/",
        &["claude"],
    ),
    agent(
        ("codex", "Codex", &sprites::CODEX),
        &[
            "<noreply@openai.com>",
            "<codex@openai.com>",
            "chatgpt.com/codex/tasks/",
        ],
        "codex/",
        &["chatgpt-codex-connector"],
    ),
    agent(
        ("copilot", "Copilot", &sprites::COPILOT),
        &["+copilot@users.noreply.github.com", "<copilot@github.com>"],
        "copilot/",
        &[
            "copilot-pull-request-reviewer",
            "copilot-swe-agent",
            "copilot",
        ],
    ),
    agent(
        ("cursor", "Cursor", &sprites::CURSOR),
        &[
            "cursor <cursoragent@cursor.com>",
            "cursor agent <cursoragent@cursor.com>",
            "made with [cursor]",
        ],
        "cursor/",
        &["cursor"],
    ),
    agent(
        ("gemini", "Gemini", &sprites::GEMINI),
        &[
            "gemini-code-assist[bot]@",
            "<gemini-code-assist@google.com>",
        ],
        "",
        &["gemini-code-assist", "gemini-cli"],
    ),
    agent(
        ("devin", "Devin", &sprites::DEVIN),
        &["devin-ai-integration[bot]@", "app.devin.ai/sessions/"],
        "devin/",
        &["devin-ai-integration"],
    ),
    agent(
        ("jules", "Jules", &sprites::JULES),
        &["google-labs-jules[bot]@", "jules.google.com/task/"],
        "",
        &["google-labs-jules"],
    ),
    agent(
        ("opencode", "OpenCode", &sprites::OPENCODE),
        &["<noreply@opencode.ai>", "generated with [opencode]"],
        "opencode/",
        &["opencode-agent"],
    ),
    agent(
        ("amp", "Amp", &sprites::AMP),
        &["<amp@ampcode.com>", "ampcode.com/threads/"],
        "",
        &[],
    ),
    agent(("cline", "Cline", &sprites::CLINE), &[], "", &[]),
    agent(
        ("roocode", "Roo Code", &sprites::ROO_CODE),
        &["<roomote@roocode.com>"],
        "",
        &["roomote"],
    ),
    agent(
        ("kilocode", "Kilo Code", &sprites::KILO_CODE),
        &[],
        "",
        &["kilo-code-bot"],
    ),
    agent(
        ("windsurf", "Windsurf", &sprites::WINDSURF),
        &[],
        "",
        &["windsurf-bot"],
    ),
    agent(
        ("goose", "Goose", &sprites::GOOSE),
        &["<opensource@block.xyz>", "<noreply@goose.ai>"],
        "",
        &[],
    ),
    agent(
        ("aider", "Aider", &sprites::AIDER),
        &["<aider@aider.chat>"],
        "",
        &[],
    ),
    agent(
        ("kiro", "Kiro", &sprites::KIRO),
        &["kiro-agent@"],
        "",
        &["kiro-agent"],
    ),
    agent(
        ("junie", "Junie", &sprites::JUNIE),
        &["<junie@jetbrains.com>"],
        "",
        &[],
    ),
    agent(
        ("openhands", "OpenHands", &sprites::OPENHANDS),
        &["<openhands@all-hands.dev>"],
        "",
        &["openhands-agent"],
    ),
    agent(
        ("qwen", "Qwen Code", &sprites::QWEN_CODE),
        &["<qwen-coder@alibabacloud.com>"],
        "",
        &[],
    ),
    agent(
        ("antigravity", "Antigravity", &sprites::ANTIGRAVITY),
        &["co-authored-by: antigravity <"],
        "",
        &[],
    ),
    agent(
        ("droid", "Droid", &sprites::DROID),
        &["factory-droid[bot]@"],
        "",
        &["factory-droid"],
    ),
    agent(
        ("replit", "Replit", &sprites::REPLIT),
        &["replit-commit-author: agent", "<agent@replit.com>"],
        "",
        &[],
    ),
    agent(("trae", "Trae", &sprites::TRAE), &["traeagent@"], "", &[]),
    agent(
        ("grok", "Grok", &sprites::GROK),
        &["<noreply@x.ai>", "co-authored-by: grok build <"],
        "",
        &[],
    ),
    agent(
        ("mistral", "Mistral", &sprites::MISTRAL),
        &["<vibe@mistral.ai>"],
        "",
        &[],
    ),
    agent(
        ("kimi", "Kimi", &sprites::KIMI),
        &["<noreply@moonshot.ai>", "<noreply@moonshot.cn>"],
        "",
        &[],
    ),
    agent(("pi", "Pi", &sprites::PI), &["<noreply@pi.dev>"], "", &[]),
];

impl Agent {
    /// The agent a person means by `text`: its id or its name, in any case, with or without
    /// spaces, and with or without a closing "Code" or "CLI", as in `Claude Code`.
    fn find(text: &str) -> Option<&'static Agent> {
        let plain = |text: &str| -> String {
            let letters = text.chars().filter(|c| c.is_ascii_alphanumeric());
            letters.map(|c| c.to_ascii_lowercase()).collect()
        };
        let named = |wanted: &str| {
            let is_wanted = |agent: &&Agent| agent.id == wanted || plain(agent.name) == wanted;
            AGENTS.iter().find(is_wanted)
        };
        let wanted = plain(text);
        let shorter = || wanted.strip_suffix("code").or(wanted.strip_suffix("cli"));
        named(&wanted).or_else(|| named(shorter()?))
    }

    /// Whether the agent signed the pull request, one of its commits or one of its reviews.
    fn signed(&self, pull: &PullRequest) -> bool {
        self.signs.iter().any(|sign| pull.text.contains(sign))
            || (!self.branch.is_empty() && pull.branch.starts_with(self.branch))
            || pull
                .reviewers
                .iter()
                .any(|who| self.bots.contains(&who.as_str()))
    }
}

/// What a pull request says about who worked on it.
pub struct PullRequest {
    /// Its description and its commits' messages, lowercase.
    text: String,
    /// The branch it comes from.
    branch: String,
    /// The accounts that reviewed it, lowercase and without `[bot]`.
    reviewers: Vec<String>,
    /// The day it was merged, as `YYYY-MM-DD`, if it was.
    merged: Option<String>,
}

impl PullRequest {
    /// Keeps what matters of a description with commit messages, a branch, the reviewers and the
    /// time of the merge.
    pub fn new<'a>(
        texts: impl Iterator<Item = &'a str>,
        branch: &str,
        reviewers: impl Iterator<Item = &'a str>,
        merged_at: Option<&str>,
    ) -> PullRequest {
        let account = |login: &str| login.to_lowercase().trim_end_matches("[bot]").to_owned();
        PullRequest {
            text: texts.collect::<Vec<_>>().join("\n").to_lowercase(),
            branch: branch.to_owned(),
            reviewers: reviewers.map(account).collect(),
            merged: merged_at.map(|time| time.chars().take(10).collect()),
        }
    }
}

/// What an account's public pull requests say about the agents it works with.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct Stats {
    /// The account's login.
    pub login: String,
    /// The day the pull requests were read, as `YYYY-MM-DD`.
    pub collected: String,
    /// How many were opened since `SINCE`.
    pub pull_requests: u32,
    /// The agents found, the most frequent first.
    pub agents: Vec<Usage>,
}

/// One agent's part in the pull requests.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Usage {
    /// The agent's id.
    pub agent: String,
    /// The pull requests it signed, or whose commits or reviews it signed.
    pub pull_requests: u32,
    /// How many of those were merged.
    pub merged: u32,
    /// The day of the last merge.
    pub last_merged: Option<String>,
    /// Whether that was at most `FED_DAYS` before the pull requests were read.
    pub fed: bool,
}

impl Stats {
    /// Counts the pull requests each agent signed. An agent is fed when one of them was merged
    /// on the day `fed_since` or later.
    pub fn count(login: &str, collected: &str, fed_since: &str, pulls: &[PullRequest]) -> Stats {
        let usage = |agent: &Agent| {
            let signed: Vec<&PullRequest> =
                pulls.iter().filter(|pull| agent.signed(pull)).collect();
            let merges = || signed.iter().filter_map(|pull| pull.merged.as_deref());
            let last = merges().max();
            Usage {
                agent: agent.id.to_owned(),
                pull_requests: signed.len() as u32,
                merged: merges().count() as u32,
                last_merged: last.map(str::to_owned),
                fed: last.is_some_and(|day| day >= fed_since),
            }
        };
        let mut agents: Vec<Usage> = AGENTS.iter().map(usage).collect();
        agents.retain(|found| found.pull_requests > 0);
        // The sort is stable, so ties keep the order of `AGENTS`.
        agents.sort_by_key(|found| Reverse(found.pull_requests));
        Stats {
            login: login.to_owned(),
            collected: collected.to_owned(),
            pull_requests: pulls.len() as u32,
            agents,
        }
    }

    /// The statistic as a Markdown table.
    pub fn report(&self) -> String {
        let (login, total, year) = (&self.login, self.pull_requests, &SINCE[..4]);
        let mut report = format!("{login} opened {total} public pull requests since {year}.\n");
        if self.agents.is_empty() {
            return report + "No coding agent signed any of them.";
        }
        report += "\n| Agent | Pull requests | Merged | Friendship | Last merge |";
        report += "\n| --- | --- | --- | --- | --- |";
        for found in &self.agents {
            let Usage {
                pull_requests: count,
                merged,
                ..
            } = found;
            let name = Agent::find(&found.agent).map_or(found.agent.as_str(), |agent| agent.name);
            let share = (f64::from(*count) * 100.0 / f64::from(total)).round();
            let level = usize::from(friendship(*merged));
            let hearts = "♥".repeat(level) + &"♡".repeat(usize::from(BEST_FRIENDS) - level);
            let last = found.last_merged.as_deref().unwrap_or("never");
            let mood = if found.fed || level == 0 {
                ""
            } else {
                ", misses you"
            };
            report +=
                &format!("\n| {name} | {count} ({share}%) | {merged} | {hearts} | {last}{mood} |");
        }
        report
    }
}

/// The highest level of friendship.
pub const BEST_FRIENDS: u8 = 5;
/// The merged pull requests it takes to reach each level, from the first.
const FRIENDSHIP: [u32; BEST_FRIENDS as usize] = [1, 5, 20, 50, 100];
/// Days an agent goes without a merged pull request before it misses you.
pub const FED_DAYS: i64 = 14;

/// The level of friendship after some merged pull requests. It never goes down.
fn friendship(merged: u32) -> u8 {
    FRIENDSHIP
        .iter()
        .filter(|&&needed| merged >= needed)
        .count() as u8
}

/// An agent as the account knows it. Merged pull requests feed it: many make a friend of it, and
/// a while without any makes it miss you.
pub struct Pet {
    pub agent: &'static Agent,
    /// How close you are, from 0, never worked together, through `BEST_FRIENDS`.
    pub level: u8,
    /// Whether it had a pull request merged lately.
    pub fed: bool,
}

impl Pet {
    /// What it does in every loop because of its bond with you.
    pub fn rituals(&self) -> Vec<Act> {
        let mut acts = Vec::new();
        if self.level > 0 {
            acts.push(if self.fed { Act::Eat } else { Act::Crave });
        }
        if self.level >= 3 {
            acts.push(Act::Love);
        }
        acts
    }

    /// What it does in its free time, with how much it likes each. A friend greets you more; an
    /// agent that misses you plays less and sleeps more.
    pub fn habits(&self) -> [(Act, f64); 11] {
        let misses_you = self.level > 0 && !self.fed;
        let play = if misses_you { 0.4 } else { 1.0 };
        let closeness = f64::from(self.level) / f64::from(BEST_FRIENDS);
        [
            (Act::Hop, play),
            (Act::Dance, 1.4 * play),
            (Act::Sing, 1.2 * play),
            (Act::Gum, play),
            (Act::Trip, 0.8 * play),
            (Act::Idea, 1.1),
            (Act::Code, 1.4),
            (Act::Look, 0.6),
            (Act::Sleep, if misses_you { 2.0 } else { 0.8 }),
            (Act::Wave, 0.5 + closeness),
            (Act::Love, closeness),
        ]
    }
}

/// The agents a comma-separated list asks for, in its order and each once, as `stats` know them.
/// `AUTO` in the list stands for the agents found in the pull requests, the most frequent first.
pub fn choose(list: &str, stats: &Stats) -> Result<Vec<Pet>, String> {
    let mut chosen: Vec<&'static Agent> = Vec::new();
    for entry in list
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        let named: Vec<&'static Agent> = if entry.eq_ignore_ascii_case(AUTO) {
            let found = stats.agents.iter();
            found
                .filter_map(|found| Agent::find(&found.agent))
                .collect()
        } else {
            vec![Agent::find(entry).ok_or_else(|| {
                let known = AGENTS.each_ref().map(|agent| agent.id).join(", ");
                format!("no agent is called {entry:?}; use {AUTO} or any of {known}")
            })?]
        };
        for agent in named {
            if !chosen.iter().any(|other| other.id == agent.id) {
                chosen.push(agent);
            }
        }
    }
    let befriend = |agent: &'static Agent| {
        let known = stats.agents.iter().find(|found| found.agent == agent.id);
        Pet {
            agent,
            level: known.map_or(0, |found| friendship(found.merged)),
            fed: known.is_some_and(|found| found.fed),
        }
    };
    Ok(chosen.into_iter().map(befriend).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pull request with a description, a branch and a reviewer.
    fn pull(text: &str, branch: &str, reviewer: &str, merged: Option<&str>) -> PullRequest {
        let texts = [text].into_iter().filter(|text| !text.is_empty());
        let reviewers = [reviewer].into_iter().filter(|login| !login.is_empty());
        PullRequest::new(texts, branch, reviewers, merged)
    }

    fn count(pulls: &[PullRequest]) -> Stats {
        Stats::count("someone", "2026-12-28", "2026-12-14", pulls)
    }

    /// The ids and levels a list gives.
    fn chosen(list: &str, stats: &Stats) -> Vec<(&'static str, u8)> {
        let pets = choose(list, stats).unwrap();
        pets.iter().map(|pet| (pet.agent.id, pet.level)).collect()
    }

    #[test]
    fn trailers_seen_on_github_count_for_their_agent_alone() {
        for (id, text) in [
            (
                "claude",
                "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            ),
            ("codex", "Co-authored-by: Codex <noreply@openai.com>"),
            ("cursor", "Co-authored-by: Cursor <cursoragent@cursor.com>"),
            (
                "grok",
                "Co-authored-by: Grok Build <cursoragent@cursor.com>",
            ),
            (
                "amp",
                "Amp-Thread-ID: https://ampcode.com/threads/T-01a2a422",
            ),
            ("opencode", "Co-Authored-By: OpenCode <noreply@opencode.ai>"),
            (
                "aider",
                "Co-authored-by: aider (gemini/gemini-3.5) <aider@aider.chat>",
            ),
            (
                "qwen",
                "Co-authored-by: Qwen-Coder <qwen-coder@alibabacloud.com>",
            ),
            (
                "openhands",
                "Co-authored-by: openhands <openhands@all-hands.dev>",
            ),
            ("mistral", "Co-Authored-By: Mistral Vibe <vibe@mistral.ai>"),
            ("junie", "Co-authored-by: Junie <junie@jetbrains.com>"),
            ("replit", "Replit-Commit-Author: Agent"),
            (
                "droid",
                "Co-authored-by: factory-droid[bot] <138933559+factory-droid[bot]@users.noreply.github.com>",
            ),
            (
                "kiro",
                "Co-authored-by: Kiro Agent <244629292+kiro-agent@users.noreply.github.com>",
            ),
            ("roocode", "Co-authored-by: Roomote <roomote@roocode.com>"),
            (
                "trae",
                "Co-authored-by: traeagent <traeagent@users.noreply.github.com>",
            ),
            (
                "jules",
                "Co-authored-by: google-labs-jules[bot] <161369871+google-labs-jules[bot]@users.noreply.github.com>",
            ),
            (
                "devin",
                "Co-Authored-By: Devin AI <158243242+devin-ai-integration[bot]@users.noreply.github.com>",
            ),
            (
                "gemini",
                "Co-authored-by: Gemini <gemini-code-assist@google.com>",
            ),
            (
                "antigravity",
                "Co-Authored-By: Antigravity <noreply@google.com>",
            ),
            ("kimi", "Co-Authored-By: Kimi <noreply@moonshot.ai>"),
            ("goose", "Co-authored-by: Goose <opensource@block.xyz>"),
            (
                "pi",
                "Co-authored-by: Claude Sonnet 5.5 via [Pi](https://pi.dev/) <noreply@pi.dev>",
            ),
        ] {
            let found = count(&[pull(text, "main", "", None)]).agents;
            let ids: Vec<&str> = found.iter().map(|usage| usage.agent.as_str()).collect();
            assert_eq!(ids, [id], "{text}");
        }
    }

    #[test]
    fn an_agent_counts_once_a_pull_request_and_only_where_it_signed() {
        let stats = count(&[
            pull(
                "🤖 Generated with [Claude Code](https://claude.com)",
                "claude/fix",
                "claude",
                None,
            ),
            pull(
                "Compare Claude, Codex and Cursor",
                "codex-notes",
                "a-person",
                None,
            ),
            pull("", "codex/fix", "Copilot-Pull-Request-Reviewer[bot]", None),
        ]);
        let found: Vec<(&str, u32)> = stats
            .agents
            .iter()
            .map(|usage| (usage.agent.as_str(), usage.pull_requests))
            .collect();
        assert_eq!(found, [("claude", 1), ("codex", 1), ("copilot", 1)]);
        assert_eq!(stats.pull_requests, 3);
    }

    #[test]
    fn merged_pull_requests_make_friends_and_recent_ones_feed() {
        let merged = |day: &'static str, count: usize, branch: &'static str| {
            (0..count).map(move |_| pull("", branch, "", Some(day)))
        };
        let pulls: Vec<PullRequest> = merged("2026-12-14T23:59:59Z", 100, "claude/x")
            .chain(merged("2026-12-13T00:00:00Z", 19, "codex/x"))
            .chain([pull("", "cursor/x", "", None)])
            .collect();
        let stats = count(&pulls);
        let pets = choose("auto, goose", &stats).unwrap();
        let bonds: Vec<(&str, u8, bool)> = pets
            .iter()
            .map(|pet| (pet.agent.id, pet.level, pet.fed))
            .collect();
        let expected = [
            ("claude", BEST_FRIENDS, true),
            ("codex", 2, false),
            ("cursor", 0, false),
            ("goose", 0, false),
        ];
        assert_eq!(bonds, expected);
        assert_eq!(stats.agents[1].last_merged.as_deref(), Some("2026-12-13"));
        let report = stats.report();
        assert!(
            report.contains("| Claude | 100 (83%) | 100 | ♥♥♥♥♥ | 2026-12-14 |"),
            "{report}"
        );
        assert!(report.contains("| Codex | 19 (16%) | 19 | ♥♥♡♡♡ | 2026-12-13, misses you |"));
        assert!(report.contains("| Cursor | 1 (1%) | 0 | ♡♡♡♡♡ | never |"));
    }

    #[test]
    fn a_list_names_agents_as_people_write_them() {
        let stats = count(&[pull("", "codex/x", "", Some("2026-12-20"))]);
        assert_eq!(chosen("auto", &stats), [("codex", 1)]);
        let list = "Claude Code, codex cli, AUTO, roo-code, Roo Code, Kilo Code,, goose";
        let expected = [
            ("claude", 0),
            ("codex", 1),
            ("roocode", 0),
            ("kilocode", 0),
            ("goose", 0),
        ];
        assert_eq!(chosen(list, &stats), expected);
        assert!(chosen("auto", &Stats::default()).is_empty());
        let error = choose("clod", &stats).err().unwrap();
        assert!(
            error.contains("\"clod\"") && error.contains("claude, codex"),
            "{error}"
        );
    }

    #[test]
    fn ids_are_unique_and_every_one_is_found() {
        for (i, agent) in AGENTS.iter().enumerate() {
            assert_eq!(
                Agent::find(agent.name).map(|found| found.id),
                Some(agent.id)
            );
            assert!(AGENTS[..i].iter().all(|other| other.id != agent.id));
        }
    }
}
