use anyhow::{Context, Result};
use std::{collections::HashSet, process::Command};

const MANAGED_USER_COMMENT: &str = "Dante SOCKS5 proxy user";

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub uid: u32,
    pub shell: String,
    pub locked: bool,
}

/// Read system account files and return only users created by socks-cli.
pub fn list_proxy_users() -> Result<Vec<User>> {
    let passwd = std::fs::read_to_string("/etc/passwd").context("failed to read /etc/passwd")?;
    let shadow = std::fs::read_to_string("/etc/shadow").unwrap_or_default();
    Ok(parse_managed_users(&passwd, &shadow))
}

fn parse_managed_users(passwd: &str, shadow: &str) -> Vec<User> {
    let locked_users: HashSet<&str> = shadow
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, ':');
            let name = fields.next()?;
            let hash = fields.next()?;
            (hash.starts_with('!') || hash.starts_with('*')).then_some(name)
        })
        .collect();
    let mut users = Vec::new();
    for line in passwd.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 7 {
            continue;
        }

        let name = fields[0];
        let Some(uid) = fields[2].parse::<u32>().ok() else {
            continue;
        };
        let comment = fields[4];
        let shell = fields[6];

        if comment != MANAGED_USER_COMMENT {
            continue;
        }

        users.push(User {
            name: name.to_string(),
            uid,
            shell: shell.to_string(),
            locked: locked_users.contains(name),
        });
    }

    users.sort_by(|a, b| a.name.cmp(&b.name));
    users
}

/// Add a new system user without a home directory and with /sbin/nologin shell.
/// This is the typical setup for Dante proxy-only users.
pub fn add_user(username: &str, password: &str) -> Result<()> {
    validate_username(username)?;
    validate_password(password)?;

    let output = Command::new("useradd")
        .args([
            "--no-create-home",
            "--shell",
            "/usr/sbin/nologin",
            "--comment",
            MANAGED_USER_COMMENT,
            username,
        ])
        .output()
        .context("failed to run useradd")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!(
            "useradd failed (exit {}): {}",
            output.status.code().unwrap_or(-1),
            stderr.trim()
        ));
    }

    if let Err(error) = set_password(username, password) {
        let rollback = Command::new("userdel").arg(username).output();
        return match rollback {
            Ok(result) if result.status.success() => {
                Err(error.context("password setup failed; the new user was rolled back"))
            }
            Ok(result) => Err(error.context(format!(
                "password setup failed and rollback exited with {}",
                result.status.code().unwrap_or(-1)
            ))),
            Err(rollback_error) => Err(error.context(format!(
                "password setup failed and rollback could not run: {rollback_error}"
            ))),
        };
    }

    Ok(())
}

/// Delete a system user previously created by socks-cli.
pub fn delete_user(username: &str) -> Result<()> {
    ensure_managed_user(username)?;

    let output = Command::new("userdel")
        .arg(username)
        .output()
        .context("failed to run userdel")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!(
            "userdel failed (exit {}): {}",
            output.status.code().unwrap_or(-1),
            stderr.trim()
        ));
    }
    Ok(())
}

/// Change a user's password using chpasswd (stdin: "user:pass\n").
pub fn set_password(username: &str, password: &str) -> Result<()> {
    use std::io::Write;
    use std::process::Stdio;

    ensure_managed_user(username)?;
    validate_password(password)?;

    let mut child = Command::new("chpasswd")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("failed to run chpasswd")?;

    let stdin = child
        .stdin
        .as_mut()
        .context("failed to open chpasswd stdin")?;
    writeln!(stdin, "{username}:{password}").context("failed to write to chpasswd")?;

    let output = child
        .wait_with_output()
        .context("failed to wait for chpasswd")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!("chpasswd failed: {}", err.trim()));
    }
    Ok(())
}

fn ensure_managed_user(username: &str) -> Result<()> {
    let passwd = std::fs::read_to_string("/etc/passwd").context("failed to read /etc/passwd")?;
    let is_managed = passwd.lines().any(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        fields.len() >= 7 && fields[0] == username && fields[4] == MANAGED_USER_COMMENT
    });

    if !is_managed {
        return Err(anyhow::anyhow!(
            "refusing to modify '{username}': the account is not managed by socks-cli"
        ));
    }

    Ok(())
}

fn validate_password(password: &str) -> Result<()> {
    if password.is_empty() {
        return Err(anyhow::anyhow!("Password cannot be empty"));
    }
    if password.contains('\n') || password.contains('\r') {
        return Err(anyhow::anyhow!("Password cannot contain a line break"));
    }
    Ok(())
}

fn validate_username(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(anyhow::anyhow!("Username cannot be empty"));
    }
    if name.len() > 32 {
        return Err(anyhow::anyhow!("Username too long (max 32 chars)"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        return Err(anyhow::anyhow!(
            "Username may only contain letters, digits, _, -, ."
        ));
    }
    if name.starts_with('-') {
        return Err(anyhow::anyhow!("Username cannot start with -"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_managed_users_and_detects_locked_accounts() {
        let passwd = concat!(
            "admin:x:1000:1000:Administrator:/home/admin:/bin/bash\n",
            "zoe:x:1002:1002:Dante SOCKS5 proxy user:/nonexistent:/usr/sbin/nologin\n",
            "alice:x:1001:1001:Dante SOCKS5 proxy user:/nonexistent:/usr/sbin/nologin\n",
        );
        let shadow = "alice:!locked:1:2:3:4:5:6:7\nzoe:$6$hash:1:2:3:4:5:6:7\n";

        let users = parse_managed_users(passwd, shadow);

        assert_eq!(users.len(), 2);
        assert_eq!(users[0].name, "alice");
        assert!(users[0].locked);
        assert_eq!(users[1].name, "zoe");
        assert!(!users[1].locked);
    }

    #[test]
    fn ignores_malformed_passwd_entries() {
        let passwd = concat!(
            "broken\n",
            "baduid:x:nope:1001:Dante SOCKS5 proxy user:/nonexistent:/usr/sbin/nologin\n",
        );

        assert!(parse_managed_users(passwd, "").is_empty());
    }

    #[test]
    fn validates_usernames() {
        assert!(validate_username("proxy-user_1.test").is_ok());
        assert!(validate_username("").is_err());
        assert!(validate_username("-option").is_err());
        assert!(validate_username("has space").is_err());
    }

    #[test]
    fn rejects_password_record_injection() {
        assert!(validate_password("a strong password").is_ok());
        assert!(validate_password("").is_err());
        assert!(validate_password("secret\nroot:hacked").is_err());
        assert!(validate_password("secret\rroot:hacked").is_err());
    }
}
