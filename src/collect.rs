//! Reading an account's public pull requests through the GitHub CLI.

use crate::agents::{FED_DAYS, PullRequest, SINCE, Stats};
use serde::Deserialize;
use serde_json::Value;
use std::error::Error;
use std::fmt;
use std::io::ErrorKind;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Why the pull requests could not be read.
#[derive(Debug)]
pub enum CollectError {
    /// `gh` is not on `PATH`.
    GhMissing,
    /// `gh` ran and failed (authentication, rate limit, query error).
    GhFailed {
        /// The account being read.
        login: String,
        /// What `gh` printed.
        message: String,
    },
    /// GitHub has no user with this login.
    AccountNotFound(String),
    /// GitHub answered in a shape this version does not understand.
    BadResponse {
        /// The account being read.
        login: String,
        /// What was wrong with the answer.
        detail: String,
    },
}

impl fmt::Display for CollectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GhMissing => f.write_str("gh not found; install it from https://cli.github.com"),
            Self::GhFailed { login, message } => {
                write!(f, "gh api failed while reading {login}: {message}")
            }
            Self::AccountNotFound(login) => write!(
                f,
                "GitHub has no user named {login}; check the login (an organization opens no \
                 pull requests of its own)"
            ),
            Self::BadResponse { login, detail } => {
                write!(f, "unexpected GitHub response for {login}: {detail}")
            }
        }
    }
}

impl Error for CollectError {}

/// Seconds in a day.
const SECONDS_PER_DAY: u64 = 86_400;
/// Days from 0000-03-01 to 1970-01-01.
const DAYS_FROM_YEAR_ZERO_TO_EPOCH: i64 = 719_468;
/// Days in the 400 years after which the Gregorian calendar repeats.
const DAYS_PER_ERA: i64 = 146_097;

/// The account's pull requests, newest first, with whatever an agent may have signed. GitHub's
/// search would be quicker to ask, but it finds pull requests that merely mention an agent.
const QUERY: &str = "query($login: String!, $after: String) { user(login: $login) { \
    pullRequests(first: 50, after: $after, orderBy: {field: CREATED_AT, direction: DESC}) { \
    pageInfo { hasNextPage endCursor } nodes { createdAt mergedAt body headRefName \
    repository { isPrivate } commits(first: 50) { nodes { commit { message } } } \
    reviews(first: 20) { nodes { author { login } } } } } } }";

/// Reads `login`'s public pull requests since `SINCE` and counts the agents that signed them.
pub fn collect(login: &str) -> Result<Stats, CollectError> {
    let mut pulls = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = parse_page(&ask(login, after.as_deref())?, login)?;
        pulls.extend(page.pulls);
        eprintln!("read {} pull requests", pulls.len());
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    let today = days_since_epoch();
    let (collected, fed_since) = (civil_date(today), civil_date(today - FED_DAYS));
    Ok(Stats::count(login, &collected, &fed_since, &pulls))
}

/// Asks `gh` for the page of `login`'s pull requests that starts `after` a cursor.
fn ask(login: &str, after: Option<&str>) -> Result<Value, CollectError> {
    let mut command = Command::new("gh");
    // -f sends every value as a string; -F would turn a numeric login into a number.
    command.args(["api", "graphql", "-f", &format!("query={QUERY}")]);
    command.args(["-f", &format!("login={login}")]);
    if let Some(cursor) = after {
        command.args(["-f", &format!("after={cursor}")]);
    }
    let output = command.output().map_err(|error| match error.kind() {
        ErrorKind::NotFound => CollectError::GhMissing,
        _ => CollectError::GhFailed {
            login: login.to_owned(),
            message: error.to_string(),
        },
    })?;
    // gh prints GitHub's answer even when it fails, so a missing user is recognized by the
    // answer rather than by gh's message.
    let response = serde_json::from_slice::<Value>(&output.stdout);
    let missing = |response: &Value| response["errors"][0]["type"] == "NOT_FOUND";
    if response.as_ref().is_ok_and(missing) {
        return Err(CollectError::AccountNotFound(login.to_owned()));
    }
    if !output.status.success() {
        return Err(CollectError::GhFailed {
            login: login.to_owned(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    response.map_err(|error| CollectError::BadResponse {
        login: login.to_owned(),
        detail: format!("gh output is not JSON: {error}"),
    })
}

/// One page of pull requests.
struct Page {
    /// The public ones opened since `SINCE`.
    pulls: Vec<PullRequest>,
    /// Where the next page starts, or `None` when no later page matters.
    next: Option<String>,
}

/// Reads one answer to `QUERY`.
fn parse_page(response: &Value, login: &str) -> Result<Page, CollectError> {
    let list = response.pointer("/data/user/pullRequests");
    let list = PullList::deserialize(list.unwrap_or(&Value::Null)).map_err(|error| {
        CollectError::BadResponse {
            login: login.to_owned(),
            detail: format!("pull requests: {error}"),
        }
    })?;
    let recent = |pull: &&Pull| pull.created_at.as_str() >= SINCE;
    let pulls = list
        .nodes
        .iter()
        .filter(recent)
        .filter(|pull| !pull.repository.is_private);
    let pulls = pulls.map(|pull| {
        let messages = pull
            .commits
            .nodes
            .iter()
            .map(|node| node.commit.message.as_str());
        let reviews = pull.reviews.iter().flat_map(|reviews| &reviews.nodes);
        // A deleted account leaves reviews without an author.
        let reviewers = reviews.filter_map(|review| Some(review.author.as_ref()?.login.as_str()));
        let texts = messages.chain([pull.body.as_str()]);
        PullRequest::new(
            texts,
            &pull.head_ref_name,
            reviewers,
            pull.merged_at.as_deref(),
        )
    });
    let more = list.page_info.has_next_page && list.nodes.iter().all(|pull| recent(&pull));
    Ok(Page {
        pulls: pulls.collect(),
        next: list.page_info.end_cursor.clone().filter(|_| more),
    })
}

/// The list of pull requests as `QUERY` selects it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullList {
    page_info: PageInfo,
    nodes: Vec<Pull>,
}

/// Where a page of a list ends.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

/// A pull request.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    created_at: String,
    merged_at: Option<String>,
    body: String,
    head_ref_name: String,
    repository: Repository,
    commits: Nodes<PullCommit>,
    reviews: Option<Nodes<Review>>,
}

/// The repository a pull request is for.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    is_private: bool,
}

/// The entries of a nested list.
#[derive(Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}

/// A commit's place in a pull request.
#[derive(Deserialize)]
struct PullCommit {
    commit: Commit,
}

/// A commit's message, trailers included.
#[derive(Deserialize)]
struct Commit {
    message: String,
}

/// A review of a pull request.
#[derive(Deserialize)]
struct Review {
    author: Option<Account>,
}

/// The account that wrote a review.
#[derive(Deserialize)]
struct Account {
    login: String,
}

/// Whole days from 1970-01-01 to now, in UTC.
fn days_since_epoch() -> i64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    elapsed.map_or(0, |elapsed| (elapsed.as_secs() / SECONDS_PER_DAY) as i64)
}

/// The Gregorian date `days` after 1970-01-01, as `YYYY-MM-DD`. Years are counted from March, so
/// that a leap day comes last.
fn civil_date(days: i64) -> String {
    let z = days + DAYS_FROM_YEAR_ZERO_TO_EPOCH;
    let era = z.div_euclid(DAYS_PER_ERA);
    let doe = z.rem_euclid(DAYS_PER_ERA);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = era * 400 + yoe + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A pull request as GitHub answers it.
    fn pull(created: &str, private: bool) -> Value {
        json!({
            "createdAt": created, "mergedAt": "2026-12-20T10:00:00Z", "body": "",
            "headRefName": "claude/x", "repository": { "isPrivate": private },
            "commits": { "nodes": [{ "commit": { "message": "fix" } }] },
            "reviews": { "nodes": [{ "author": null }, { "author": { "login": "Cursor" } }] },
        })
    }

    fn page(nodes: &[Value], more: bool) -> Value {
        let info = json!({ "hasNextPage": more, "endCursor": "abc" });
        json!({ "data": { "user": { "pullRequests": { "pageInfo": info, "nodes": nodes } } } })
    }

    #[test]
    fn private_pull_requests_are_left_out_and_every_page_is_read() {
        let nodes = [
            pull("2026-01-01T00:00:00Z", false),
            pull("2025-01-01T00:00:00Z", true),
        ];
        let read = parse_page(&page(&nodes, true), "someone").unwrap();
        assert_eq!(read.next.as_deref(), Some("abc"));
        let stats = Stats::count("someone", "2026-12-28", "2026-12-14", &read.pulls);
        assert_eq!(stats.pull_requests, 1);
        let found: Vec<&str> = stats
            .agents
            .iter()
            .map(|usage| usage.agent.as_str())
            .collect();
        assert_eq!(found, ["claude", "cursor"]);
        assert!(
            parse_page(&page(&nodes, false), "someone")
                .unwrap()
                .next
                .is_none()
        );
    }

    #[test]
    fn reading_stops_at_the_pull_requests_older_than_the_agents() {
        let nodes = [
            pull("2023-01-01T00:00:00Z", false),
            pull("2022-12-31T23:59:59Z", false),
        ];
        let read = parse_page(&page(&nodes, true), "someone").unwrap();
        assert_eq!((read.pulls.len(), read.next), (1, None));
    }

    #[test]
    fn an_unexpected_answer_is_an_error() {
        let error = parse_page(&json!({ "data": { "user": null } }), "someone")
            .err()
            .unwrap();
        assert!(
            error
                .to_string()
                .starts_with("unexpected GitHub response for someone")
        );
    }

    #[test]
    fn days_become_dates() {
        for (days, date) in [
            (0, "1970-01-01"),
            (19_782, "2024-02-29"),
            (20_815, "2026-12-28"),
        ] {
            assert_eq!(civil_date(days), date);
        }
    }
}
