use std::path::Path;

use anyhow::{anyhow, Result};

/// The only variable rbxsync takes from a `.env` file.
pub const API_KEY_VAR: &str = "RBXSYNC_API_KEY";

/// Reads `RBXSYNC_API_KEY` from the `.env` file next to the config file.
///
/// Only that one variable is read, and nothing is written into the process
/// environment: a `.env` in a cloned project could otherwise set variables
/// such as `HTTPS_PROXY` for the requests that carry the API key. The file is
/// looked up in the config file's directory only, never in parent directories.
/// A missing file is not an error; a malformed one is.
pub fn api_key_from_dotenv(config: &Path) -> Result<Option<String>> {
    let dir = config
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let path = dir.join(".env");

    let entries = match dotenvy::from_path_iter(&path) {
        Ok(entries) => entries,
        Err(err) if err.not_found() => return Ok(None),
        Err(err) => return Err(redacted(err, &path)),
    };

    let mut key = None;
    for (index, entry) in entries.enumerate() {
        let (name, value) = entry.map_err(|err| match err {
            // dotenvy's message quotes the whole line, which may hold the key.
            dotenvy::Error::LineParse(..) => {
                anyhow!(
                    "malformed {}: entry {} could not be parsed",
                    path.display(),
                    index + 1
                )
            }
            other => redacted(other, &path),
        })?;
        if name == API_KEY_VAR {
            key = Some(value);
        }
    }
    Ok(key)
}

/// An I/O or encoding error, without any text taken from the file.
fn redacted(err: dotenvy::Error, path: &Path) -> anyhow::Error {
    match err {
        dotenvy::Error::Io(io) => anyhow!(io).context(format!("failed to read {}", path.display())),
        _ => anyhow!("failed to read {}", path.display()),
    }
}
