use advent_of_code_2026::{YEAR, input_path, parse_day};
use reqwest::{
    StatusCode,
    blocking::Client,
    header::{CONTENT_TYPE, COOKIE, HeaderValue},
    redirect::Policy,
};
use std::{env, error::Error, fs, io::Write, path::Path, process::ExitCode, time::Duration};
use tempfile::NamedTempFile;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let day = match (args.next(), args.next()) {
        (Some(arg), None) if arg == "--help" || arg == "-h" => {
            println!("Usage: download-input <day>");
            return Ok(());
        }
        (Some(arg), None) => parse_day(&arg)?,
        _ => return Err("Usage: download-input <day>".into()),
    };

    let path = input_path(day);
    if path.try_exists()? {
        if !path.is_file() {
            return Err(format!("{} is not a file.", path.display()).into());
        }
        println!("Input already exists at {}", path.display());
        return Ok(());
    }

    let input = download(day)?;
    save_input(&path, &input)?;
    println!("Saved {}", path.display());
    Ok(())
}

fn download(day: u8) -> Result<Vec<u8>, Box<dyn Error>> {
    let session = env::var("AOC_SESSION_ID")
        .map_err(|error| format!("Could not read AOC_SESSION_ID: {error}"))?;
    let session = session.trim();
    // Session id should be a hexadecimal string
    if session.is_empty() || !session.bytes().all(|b: u8| b.is_ascii_hexdigit()) {
        return Err(
            "AOC_SESSION_ID must contain the session cookie value, a hexadecimal string.".into(),
        );
    }

    let mut cookie = HeaderValue::from_str(&format!("session={session}"))
        .map_err(|_| "AOC_SESSION_ID must contain the session cookie value.")?;
    cookie.set_sensitive(true);
    let response = Client::builder()
        .user_agent("https://github.com/MizardX/AdventOfCode_2026")
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .build()?
        .get(format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .header(COOKIE, cookie)
        .send()?;

    let status = response.status();
    match status {
        StatusCode::OK => {}
        StatusCode::NOT_FOUND => {
            return Err(format!("Day {day} is not available (HTTP {status}).").into());
        }
        StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            return Err(
                format!("Advent of Code returned HTTP {status}. Check AOC_SESSION_ID.").into(),
            );
        }
        _ => return Err(format!("Advent of Code returned HTTP {status}.").into()),
    }
    let media_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next());
    if !media_type.is_some_and(|value| value.trim().eq_ignore_ascii_case("text/plain")) {
        return Err("Expected a plain-text puzzle input from Advent of Code.".into());
    }
    Ok(response.bytes()?.to_vec())
}

fn save_input(path: &Path, input: &[u8]) -> Result<(), Box<dyn Error>> {
    let directory = path.parent().ok_or("Input path has no parent directory.")?;
    fs::create_dir_all(directory)?;
    let mut file = NamedTempFile::new_in(directory)?;
    file.write_all(input)?;
    file.persist_noclobber(path)
        .map_err(|error| format!("Could not save {}: {}", path.display(), error.error))?;
    Ok(())
}
