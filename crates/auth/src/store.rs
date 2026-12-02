use rand::{rngs::OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthApp {
    pub app_id: String,
    pub project_id: String,
    pub api_key: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub uid: String,
    pub app_id: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub phone_number: Option<String>,
    pub display_name: Option<String>,
    pub photo_url: Option<String>,
    pub providers: Vec<String>,
    pub disabled: bool,
    pub valid_since: String,
    pub created_at: String,
    pub last_login_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RefreshTokenRecord {
    pub token_hash: String,
    pub app_id: String,
    pub project_id: String,
    pub uid: String,
    pub sign_in_provider: String,
    pub revoked: bool,
    pub expires_at: u64,
}

#[derive(Clone)]
pub struct AuthStore {
    conn: Arc<Mutex<Connection>>,
    admin_db_path: PathBuf,
}

impl AuthStore {
    fn get_conn(&self) -> anyhow::Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| anyhow::anyhow!("Auth database lock poisoned: {}", e))
    }

    pub fn new(data_dir: &Path) -> anyhow::Result<Self> {
        std::fs::create_dir_all(data_dir)?;
        let db_path = data_dir.join("auth.db");
        let admin_db_path = data_dir.join("admin.db");

        let conn = Connection::open(&db_path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
            admin_db_path,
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

        let version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                row.get::<_, Option<i64>>(0)
            })
            .unwrap_or(None)
            .unwrap_or(0);

        if version < 1 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS auth_config (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS apps (
                    app_id TEXT PRIMARY KEY,
                    project_id TEXT UNIQUE NOT NULL,
                    api_key TEXT UNIQUE NOT NULL,
                    name TEXT NOT NULL,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS users (
                    uid TEXT PRIMARY KEY,
                    app_id TEXT NOT NULL,
                    email TEXT,
                    email_verified INTEGER NOT NULL DEFAULT 0,
                    phone_number TEXT,
                    display_name TEXT,
                    photo_url TEXT,
                    providers TEXT NOT NULL DEFAULT '[]',
                    disabled INTEGER NOT NULL DEFAULT 0,
                    valid_since TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    last_login_at TEXT
                );

                CREATE INDEX IF NOT EXISTS idx_users_app_id ON users(app_id);

                CREATE TABLE IF NOT EXISTS refresh_tokens (
                    token_hash TEXT PRIMARY KEY,
                    app_id TEXT NOT NULL,
                    project_id TEXT NOT NULL,
                    uid TEXT NOT NULL,
                    sign_in_provider TEXT NOT NULL,
                    revoked INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    expires_at INTEGER NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_refresh_tokens_uid ON refresh_tokens(app_id, uid);

                INSERT INTO schema_version (version, applied_at)
                VALUES (1, datetime('now'));",
            )?;
        }

        Ok(())
    }

    pub fn get_or_create_jwt_secret(&self) -> anyhow::Result<Vec<u8>> {
        let conn = self.get_conn()?;
        let existing: Option<String> = conn
            .query_row(
                "SELECT value FROM auth_config WHERE key = 'jwt_secret'",
                [],
                |row| row.get(0),
            )
            .optional()?;

        if let Some(hex_secret) = existing {
            return Ok(hex::decode(hex_secret)?);
        }

        let mut secret = vec![0u8; 32];
        OsRng.fill_bytes(&mut secret);
        let hex_secret = hex::encode(&secret);
        conn.execute(
            "INSERT INTO auth_config (key, value) VALUES ('jwt_secret', ?1)",
            params![hex_secret],
        )?;
        Ok(secret)
    }

    pub fn register_app(
        &self,
        app_id: &str,
        project_id: &str,
        api_key: &str,
        name: &str,
    ) -> anyhow::Result<AuthApp> {
        let conn = self.get_conn()?;
        let now = now_secs().to_string();
        conn.execute(
            "INSERT INTO apps (app_id, project_id, api_key, name, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(app_id) DO UPDATE SET
                project_id = excluded.project_id,
                api_key = excluded.api_key,
                name = excluded.name",
            params![app_id, project_id, api_key, name, now],
        )?;

        Ok(AuthApp {
            app_id: app_id.to_string(),
            project_id: project_id.to_string(),
            api_key: api_key.to_string(),
            name: name.to_string(),
        })
    }

    pub fn resolve_app_by_api_key(&self, api_key: &str) -> anyhow::Result<Option<AuthApp>> {
        {
            let conn = self.get_conn()?;
            let found = conn
                .query_row(
                    "SELECT app_id, project_id, api_key, name FROM apps WHERE api_key = ?1",
                    params![api_key],
                    |row| {
                        Ok(AuthApp {
                            app_id: row.get(0)?,
                            project_id: row.get(1)?,
                            api_key: row.get(2)?,
                            name: row.get(3)?,
                        })
                    },
                )
                .optional()?;
            if found.is_some() {
                return Ok(found);
            }
        }

        // Fallback: check Console's admin.db if present in the same data_dir.
        if self.admin_db_path.exists() {
            if let Ok(admin_conn) = Connection::open(&self.admin_db_path) {
                let found = admin_conn
                    .query_row(
                        "SELECT id, project_id, api_key, name FROM apps WHERE api_key = ?1",
                        params![api_key],
                        |row| {
                            Ok(AuthApp {
                                app_id: row.get(0)?,
                                project_id: row.get(1)?,
                                api_key: row.get(2)?,
                                name: row.get(3)?,
                            })
                        },
                    )
                    .optional()?;
                if found.is_some() {
                    return Ok(found);
                }
            }
        }

        Ok(None)
    }

    pub fn upsert_user(&self, user: &AuthUser) -> anyhow::Result<()> {
        let conn = self.get_conn()?;
        let providers_json = serde_json::to_string(&user.providers)?;
        conn.execute(
            "INSERT INTO users (
                uid, app_id, email, email_verified, phone_number, display_name,
                photo_url, providers, disabled, valid_since, created_at, last_login_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(uid) DO UPDATE SET
                email = excluded.email,
                email_verified = excluded.email_verified,
                phone_number = excluded.phone_number,
                display_name = excluded.display_name,
                photo_url = excluded.photo_url,
                providers = excluded.providers,
                disabled = excluded.disabled,
                valid_since = excluded.valid_since,
                last_login_at = excluded.last_login_at",
            params![
                user.uid,
                user.app_id,
                user.email,
                user.email_verified as i64,
                user.phone_number,
                user.display_name,
                user.photo_url,
                providers_json,
                user.disabled as i64,
                user.valid_since,
                user.created_at,
                user.last_login_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_user(&self, app_id: &str, uid: &str) -> anyhow::Result<Option<AuthUser>> {
        {
            let conn = self.get_conn()?;
            let found = conn
                .query_row(
                    "SELECT uid, app_id, email, email_verified, phone_number, display_name,
                            photo_url, providers, disabled, valid_since, created_at, last_login_at
                     FROM users WHERE app_id = ?1 AND uid = ?2",
                    params![app_id, uid],
                    |row| {
                        let providers_raw: String = row.get(7)?;
                        let providers: Vec<String> =
                            serde_json::from_str(&providers_raw).unwrap_or_default();
                        Ok(AuthUser {
                            uid: row.get(0)?,
                            app_id: row.get(1)?,
                            email: row.get(2)?,
                            email_verified: row.get::<_, i64>(3)? != 0,
                            phone_number: row.get(4)?,
                            display_name: row.get(5)?,
                            photo_url: row.get(6)?,
                            providers,
                            disabled: row.get::<_, i64>(8)? != 0,
                            valid_since: row.get(9)?,
                            created_at: row.get(10)?,
                            last_login_at: row.get(11)?,
                        })
                    },
                )
                .optional()?;
            if found.is_some() {
                return Ok(found);
            }
        }

        // Fallback: check Console's admin.db app_users if present.
        if self.admin_db_path.exists() {
            if let Ok(admin_conn) = Connection::open(&self.admin_db_path) {
                let found = admin_conn
                    .query_row(
                        "SELECT uid, app_id, email, phone, display_name, providers, disabled, created_at, last_sign_in_at
                         FROM app_users WHERE app_id = ?1 AND uid = ?2",
                        params![app_id, uid],
                        |row| {
                            let providers_raw: String = row.get(5)?;
                            let providers: Vec<String> =
                                serde_json::from_str(&providers_raw).unwrap_or_default();
                            let created_at: String = row.get(7)?;
                            Ok(AuthUser {
                                uid: row.get(0)?,
                                app_id: row.get(1)?,
                                email: row.get(2)?,
                                email_verified: false,
                                phone_number: row.get(3)?,
                                display_name: row.get(4)?,
                                photo_url: None,
                                providers,
                                disabled: row.get::<_, i64>(6)? != 0,
                                valid_since: created_at.clone(),
                                created_at,
                                last_login_at: row.get(8)?,
                            })
                        },
                    )
                    .optional()?;
                if found.is_some() {
                    return Ok(found);
                }
            }
        }

        Ok(None)
    }

    pub fn issue_refresh_token(
        &self,
        app_id: &str,
        project_id: &str,
        uid: &str,
        sign_in_provider: &str,
        ttl_secs: u64,
    ) -> anyhow::Result<String> {
        let mut raw_bytes = [0u8; 32];
        OsRng.fill_bytes(&mut raw_bytes);
        let raw_token = hex::encode(raw_bytes);
        let token_hash = hash_token(&raw_token);
        let now = now_secs();
        let expires_at = now + ttl_secs;

        let conn = self.get_conn()?;
        conn.execute(
            "INSERT INTO refresh_tokens (
                token_hash, app_id, project_id, uid, sign_in_provider, revoked, created_at, expires_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7)",
            params![
                token_hash,
                app_id,
                project_id,
                uid,
                sign_in_provider,
                now.to_string(),
                expires_at as i64,
            ],
        )?;

        Ok(raw_token)
    }

    pub fn verify_refresh_token(
        &self,
        raw_token: &str,
    ) -> anyhow::Result<Option<RefreshTokenRecord>> {
        let token_hash = hash_token(raw_token);
        let conn = self.get_conn()?;
        let rec = conn
            .query_row(
                "SELECT token_hash, app_id, project_id, uid, sign_in_provider, revoked, expires_at
                 FROM refresh_tokens WHERE token_hash = ?1",
                params![token_hash],
                |row| {
                    Ok(RefreshTokenRecord {
                        token_hash: row.get(0)?,
                        app_id: row.get(1)?,
                        project_id: row.get(2)?,
                        uid: row.get(3)?,
                        sign_in_provider: row.get(4)?,
                        revoked: row.get::<_, i64>(5)? != 0,
                        expires_at: row.get::<_, i64>(6)? as u64,
                    })
                },
            )
            .optional()?;

        Ok(rec.filter(|r| !r.revoked && r.expires_at > now_secs()))
    }

    pub fn revoke_refresh_token(&self, app_id: &str, raw_token: &str) -> anyhow::Result<bool> {
        let token_hash = hash_token(raw_token);
        let conn = self.get_conn()?;
        let updated = conn.execute(
            "UPDATE refresh_tokens SET revoked = 1 WHERE app_id = ?1 AND token_hash = ?2",
            params![app_id, token_hash],
        )?;
        Ok(updated > 0)
    }

    pub fn revoke_user_refresh_tokens(&self, app_id: &str, uid: &str) -> anyhow::Result<usize> {
        let conn = self.get_conn()?;
        let updated = conn.execute(
            "UPDATE refresh_tokens SET revoked = 1 WHERE app_id = ?1 AND uid = ?2",
            params![app_id, uid],
        )?;
        Ok(updated)
    }
}

fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
