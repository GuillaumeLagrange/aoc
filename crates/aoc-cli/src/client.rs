use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use scraper::{Html, Selector};

use crate::year_dir;

const BASE: &str = "https://adventofcode.com";
// https://www.reddit.com/r/adventofcode/wiki/faqs/automation
const USER_AGENT: &str = "github.com/GuillaumeLagrange/aoc by guillaume@glagrange.eu";

fn session_file() -> Result<PathBuf> {
    let config = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?).join(".config"),
    };
    Ok(config.join("adventofcode.session"))
}

/// `$AOC_SESSION`, else `~/.config/adventofcode.session` (shared with aoc-cli).
fn session() -> Option<String> {
    if let Ok(token) = std::env::var("AOC_SESSION") {
        return Some(token.trim().to_owned());
    }
    let token = fs::read_to_string(session_file().ok()?).ok()?;
    Some(token.trim().to_owned())
}

pub fn save_session(token: &str) -> Result<()> {
    let path = session_file()?;
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, token.trim())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    println!("saved session to {}", path.display());
    Ok(())
}

fn get(url: &str, session: Option<&str>) -> Result<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .user_agent(USER_AGENT)
        .build()
        .into();
    let mut request = agent.get(url);
    if let Some(token) = session {
        request = request.header("Cookie", format!("session={token}"));
    }
    match request.call() {
        Ok(mut response) => Ok(response.body_mut().read_to_string()?),
        Err(ureq::Error::StatusCode(404)) => bail!("{url}: not unlocked yet"),
        Err(ureq::Error::StatusCode(400 | 500)) => {
            bail!("{url}: rejected, the session token is missing or expired (`cargo aoc login`)")
        }
        Err(err) => Err(err).with_context(|| format!("GET {url}")),
    }
}

fn day_dir(year: u16, day: u8) -> PathBuf {
    year_dir(year).join("src").join(format!("day{day:02}"))
}

pub fn input_path(year: u16, day: u8) -> PathBuf {
    day_dir(year, day).join("input.txt")
}

/// Downloads the input once, and with `puzzle` the description (always refreshed, so part 2
/// shows up) and any new `exampleN.txt`. Existing example files are never overwritten.
pub fn fetch(year: u16, day: u8, puzzle: bool) -> Result<()> {
    let dir = day_dir(year, day);
    fs::create_dir_all(&dir)?;
    let session = session();
    let url = format!("{BASE}/{year}/day/{day}");

    if puzzle {
        let html = get(&url, session.as_deref())?;
        let (markdown, examples) = parse_puzzle(&html)?;
        fs::write(dir.join("puzzle.md"), format!("<{url}>\n\n{markdown}\n"))?;
        println!("wrote {year}/src/day{day:02}/puzzle.md");
        for (i, example) in examples.iter().enumerate() {
            let path = dir.join(format!("example{}.txt", i + 1));
            if path.exists() {
                continue;
            }
            fs::write(&path, example)?;
            let first = example.lines().next().unwrap_or_default();
            println!(
                "wrote {year}/src/day{day:02}/example{}.txt ({} lines): {first:.40}",
                i + 1,
                example.lines().count()
            );
        }
    }

    let input = dir.join("input.txt");
    if !input.exists() {
        let Some(session) = session else {
            bail!("no session token: run `cargo aoc login <token>` or set AOC_SESSION");
        };
        let data = get(&format!("{url}/input"), Some(&session))?;
        fs::write(&input, data)?;
        println!("wrote {year}/src/day{day:02}/input.txt");
    }
    Ok(())
}

/// Puzzle articles as markdown, plus the content of every `<pre><code>` block.
fn parse_puzzle(html: &str) -> Result<(String, Vec<String>)> {
    let document = Html::parse_document(html);
    let articles = Selector::parse("article.day-desc").unwrap();
    let code = Selector::parse("pre > code").unwrap();

    let mut markdown = Vec::new();
    let mut examples = Vec::new();
    for article in document.select(&articles) {
        markdown.push(htmd::convert(article.html()).context("converting puzzle to markdown")?);
        for block in article.select(&code) {
            let mut text: String = block.text().collect();
            if !text.ends_with('\n') {
                text.push('\n');
            }
            examples.push(text);
        }
    }
    if markdown.is_empty() {
        bail!("no puzzle description in page");
    }
    Ok((markdown.join("\n\n"), examples))
}
