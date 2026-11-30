use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand::RngCore;
use rusqlite::{params, Connection};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct AdminRecord {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: String,
    pub disabled: bool,
}

#[derive(Debug, Clone)]
pub struct AdminSummary {
    pub id: String,
    pub username: String,
    pub role: String,
    pub created_at: String,
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppRecord {
    pub id: String,
    pub name: String,
    pub project_id: String,
    pub api_key: String,
    pub created_at: String,
}

#[derive(Clone)]
pub struct AdminStore {
    conn: Arc<Mutex<Connection>>,
}

impl AdminStore {
    fn get_conn(&self) -> anyhow::Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| anyhow::anyhow!("Admin database lock poisoned: {}", e))
    }

    pub fn new(db_path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(db_path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.run_migrations()?;
        Ok(store)
    }

    fn run_migrations(&self) -> anyhow::Result<()> {
        let conn = self.get_conn()?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
            [],
        )?;

        let mut stmt = conn.prepare("SELECT MAX(version) FROM schema_version")?;
        let current_version: Option<i64> = stmt.query_row([], |row| row.get(0)).unwrap_or(None);
        let version = current_version.unwrap_or(0);

        if version < 1 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS admins (
                    id TEXT PRIMARY KEY,
                    username TEXT UNIQUE NOT NULL,
                    password_hash TEXT NOT NULL,
                    role TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    disabled INTEGER NOT NULL DEFAULT 0
                );

                CREATE TABLE IF NOT EXISTS admin_sessions (
                    id TEXT PRIMARY KEY,
                    admin_id TEXT NOT NULL,
                    session_hash TEXT UNIQUE NOT NULL,
                    expires_at TEXT NOT NULL,
                    ip TEXT,
                    user_agent TEXT,
                    FOREIGN KEY(admin_id) REFERENCES admins(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS admin_tokens (
                    id TEXT PRIMARY KEY,
                    admin_id TEXT NOT NULL,
                    name TEXT NOT NULL,
                    token_hash TEXT UNIQUE NOT NULL,
                    expires_at TEXT,
                    last_used TEXT,
                    FOREIGN KEY(admin_id) REFERENCES admins(id) ON DELETE CASCADE
                );

                INSERT INTO schema_version (version, applied_at)
                VALUES (1, datetime('now'));",
            )?;
        }

        if version < 2 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS apps (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    project_id TEXT UNIQUE NOT NULL,
                    api_key TEXT NOT NULL,
                    created_at TEXT NOT NULL
                );

                INSERT INTO schema_version (version, applied_at)
                VALUES (2, datetime('now'));",
            )?;
        }

        Ok(())
    }

    pub fn count_admins(&self) -> anyhow::Result<usize> {
        let conn = self.get_conn()?;
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM admins", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    pub fn hash_password(password: &str) -> anyhow::Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Argon2 hash error: {}", e))?
            .to_string();
        Ok(hash)
    }

    pub fn verify_password(password: &str, hash: &str) -> bool {
        let parsed_hash = match PasswordHash::new(hash) {
            Ok(h) => h,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok()
    }

    fn hash_token(token: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn create_admin(
        &self,
        username: &str,
        password: &str,
        role: &str,
    ) -> anyhow::Result<AdminRecord> {
        if password.len() < 10 {
            anyhow::bail!("Password must be at least 10 characters long");
        }
        let password_hash = Self::hash_password(password)?;
        let id = flamebase_common::generate_id("adm");
        let now = chrono_now();

        let conn = self.get_conn()?;
        conn.execute(
            "INSERT INTO admins (id, username, password_hash, role, created_at, disabled)
             VALUES (?1, ?2, ?3, ?4, ?5, 0)",
            params![id, username, password_hash, role, now],
        )?;

        Ok(AdminRecord {
            id,
            username: username.to_string(),
            password_hash,
            role: role.to_string(),
            created_at: now,
            disabled: false,
        })
    }

    pub fn reset_password(&self, username: &str, new_password: &str) -> anyhow::Result<()> {
        if new_password.len() < 10 {
            anyhow::bail!("Password must be at least 10 characters long");
        }
        let new_hash = Self::hash_password(new_password)?;

        let conn = self.get_conn()?;
        let mut stmt = conn.prepare("SELECT id FROM admins WHERE username = ?1")?;
        let admin_id: String = stmt
            .query_row(params![username], |row| row.get(0))
            .map_err(|_| anyhow::anyhow!("Administrator '{}' not found", username))?;

        conn.execute(
            "UPDATE admins SET password_hash = ?1 WHERE id = ?2",
            params![new_hash, admin_id],
        )?;
        conn.execute(
            "DELETE FROM admin_sessions WHERE admin_id = ?1",
            params![admin_id],
        )?;
        conn.execute(
            "DELETE FROM admin_tokens WHERE admin_id = ?1",
            params![admin_id],
        )?;

        Ok(())
    }

    pub fn list_admins(&self) -> anyhow::Result<Vec<AdminSummary>> {
        let conn = self.get_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, username, role, created_at, disabled FROM admins ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let disabled_int: i32 = row.get(4)?;
            Ok(AdminSummary {
                id: row.get(0)?,
                username: row.get(1)?,
                role: row.get(2)?,
                created_at: row.get(3)?,
                disabled: disabled_int != 0,
            })
        })?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn authenticate(
        &self,
        username: &str,
        password: &str,
    ) -> anyhow::Result<Option<AdminRecord>> {
        let conn = self.get_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, username, password_hash, role, created_at, disabled
             FROM admins WHERE username = ?1",
        )?;

        let res = stmt.query_row(params![username], |row| {
            let disabled_int: i32 = row.get(5)?;
            Ok(AdminRecord {
                id: row.get(0)?,
                username: row.get(1)?,
                password_hash: row.get(2)?,
                role: row.get(3)?,
                created_at: row.get(4)?,
                disabled: disabled_int != 0,
            })
        });

        match res {
            Ok(record) => {
                if record.disabled {
                    return Ok(None);
                }
                if Self::verify_password(password, &record.password_hash) {
                    Ok(Some(record))
                } else {
                    Ok(None)
                }
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(anyhow::anyhow!(
                "Database error during authentication: {}",
                e
            )),
        }
    }

    pub fn create_session(
        &self,
        admin_id: &str,
        ip: Option<&str>,
        user_agent: Option<&str>,
        ttl_seconds: i64,
    ) -> anyhow::Result<String> {
        let mut raw_bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut raw_bytes);
        let token = hex::encode(raw_bytes);
        let session_hash = Self::hash_token(&token);
        let id = flamebase_common::generate_id("sess");
        let expires_at = (epoch_secs() + ttl_seconds as u64).to_string();

        let conn = self.get_conn()?;
        conn.execute(
            "INSERT INTO admin_sessions (id, admin_id, session_hash, expires_at, ip, user_agent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, admin_id, session_hash, expires_at, ip, user_agent],
        )?;

        Ok(token)
    }

    pub fn verify_session(&self, token: &str) -> anyhow::Result<Option<AdminRecord>> {
        let session_hash = Self::hash_token(token);
        let now = epoch_secs();

        let conn = self.get_conn()?;
        let mut stmt = conn.prepare(
            "SELECT a.id, a.username, a.password_hash, a.role, a.created_at, a.disabled, s.expires_at, s.id
             FROM admin_sessions s
             JOIN admins a ON s.admin_id = a.id
             WHERE s.session_hash = ?1",
        )?;

        let row = stmt.query_row(params![session_hash], |row| {
            let disabled_int: i32 = row.get(5)?;
            let expires_at_str: String = row.get(6)?;
            let sess_id: String = row.get(7)?;
            Ok((
                AdminRecord {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    password_hash: row.get(2)?,
                    role: row.get(3)?,
                    created_at: row.get(4)?,
                    disabled: disabled_int != 0,
                },
                expires_at_str,
                sess_id,
            ))
        });

        match row {
            Ok((admin, expires_at_str, sess_id)) => {
                let expires_at = expires_at_str.parse::<u64>().unwrap_or(0);
                if expires_at < now {
                    let _ =
                        conn.execute("DELETE FROM admin_sessions WHERE id = ?1", params![sess_id]);
                    return Ok(None);
                }
                if admin.disabled {
                    return Ok(None);
                }
                Ok(Some(admin))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(anyhow::anyhow!("Session verification error: {}", e)),
        }
    }

    pub fn delete_session(&self, token: &str) -> anyhow::Result<()> {
        let session_hash = Self::hash_token(token);
        let conn = self.get_conn()?;
        conn.execute(
            "DELETE FROM admin_sessions WHERE session_hash = ?1",
            params![session_hash],
        )?;
        Ok(())
    }

    pub fn list_apps(&self) -> anyhow::Result<Vec<AppRecord>> {
        let conn = self.get_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, project_id, api_key, created_at FROM apps ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(AppRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                project_id: row.get(2)?,
                api_key: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        let mut apps = Vec::new();
        for row in rows {
            apps.push(row?);
        }
        Ok(apps)
    }

    pub fn create_app(&self, name: &str, project_id: Option<&str>) -> anyhow::Result<AppRecord> {
        let mut rand_bytes = [0u8; 16];
        OsRng.fill_bytes(&mut rand_bytes);
        let id = format!(
            "1:{}:web:{}",
            u32::from_be_bytes([rand_bytes[0], rand_bytes[1], rand_bytes[2], rand_bytes[3]]),
            hex::encode(&rand_bytes[4..12])
        );

        let mut key_bytes = [0u8; 16];
        OsRng.fill_bytes(&mut key_bytes);
        let api_key = format!("fb_{}", hex::encode(key_bytes));

        let slug = match project_id.map(str::trim).filter(|s| !s.is_empty()) {
            Some(pid) => pid.to_lowercase(),
            None => {
                let base: String = name
                    .to_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect();
                let trimmed = base.trim_matches('-');
                let prefix = if trimmed.is_empty() { "app" } else { trimmed };
                format!("{}-{}", prefix, hex::encode(&rand_bytes[12..15]))
            }
        };

        let created_at = chrono_now();
        let conn = self.get_conn()?;
        conn.execute(
            "INSERT INTO apps (id, name, project_id, api_key, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, name, slug, api_key, created_at],
        )?;

        Ok(AppRecord {
            id,
            name: name.to_string(),
            project_id: slug,
            api_key,
            created_at,
        })
    }

    pub fn get_app(&self, id: &str) -> anyhow::Result<Option<AppRecord>> {
        let conn = self.get_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, project_id, api_key, created_at FROM apps WHERE id = ?1 OR project_id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], |row| {
            Ok(AppRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                project_id: row.get(2)?,
                api_key: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        if let Some(row) = rows.next() {
            Ok(Some(row?))
        } else {
            Ok(None)
        }
    }
}

fn epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn chrono_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}", now)
}
