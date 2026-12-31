//! First startup only. Operator recovery always goes through the CLI.
use std::{ffi::OsString, fs::File, io::Read, path::Path};

use backend::{
    identity::{validate_name, validate_password},
    AppState,
};

#[cfg(test)]
mod tests;

const SETUP: &str = "Set MYLINK_ROOT_USERNAME and one of MYLINK_ROOT_PASSWORD_FILE or MYLINK_ROOT_PASSWORD, or run mylink admin init-root NAME.";

fn read_secret(path: &Path) -> Result<String, &'static str> {
    let mut password = String::new();
    // Allow a 1024-byte password plus CRLF and read one extra byte to detect overflow.
    File::open(path)
        .and_then(|file| file.take(1027).read_to_string(&mut password))
        .map_err(|_| "Cannot read MYLINK_ROOT_PASSWORD_FILE. Check the mount, permissions and UTF-8 encoding.")?;
    if password.ends_with('\n') {
        password.pop();
        if password.ends_with('\r') {
            password.pop();
        }
    }
    Ok(password)
}

pub async fn ensure_root(
    state: &AppState,
    setting: impl Fn(&str) -> Option<OsString>,
) -> Result<(), &'static str> {
    if state
        .has_root()
        .await
        .map_err(|_| "Cannot read root account from the database.")?
    {
        return Ok(());
    }

    let name = setting("MYLINK_ROOT_USERNAME")
        .ok_or(SETUP)?
        .into_string()
        .map_err(|_| "MYLINK_ROOT_USERNAME must be valid UTF-8.")?;
    validate_name(&name).map_err(|_| "Invalid MYLINK_ROOT_USERNAME. Use 1 to 128 UTF-8 bytes without control characters or surrounding whitespace.")?;
    let secret = match (
        setting("MYLINK_ROOT_PASSWORD"),
        setting("MYLINK_ROOT_PASSWORD_FILE"),
    ) {
        (Some(_), Some(_)) => {
            return Err("Choose only one of MYLINK_ROOT_PASSWORD and MYLINK_ROOT_PASSWORD_FILE.")
        }
        (None, Some(path)) => read_secret(Path::new(&path))?,
        (Some(value), None) => value
            .into_string()
            .map_err(|_| "MYLINK_ROOT_PASSWORD must be valid UTF-8.")?,
        (None, None) => return Err(SETUP),
    };
    if secret.contains(['\r', '\n', '\0']) {
        return Err("Use a single-line root password without NUL characters.");
    }
    validate_password(&secret)?;
    state
        .init_root(&name, secret)
        .await
        .map_err(super::root_error)
}
