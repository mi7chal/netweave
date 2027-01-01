use super::Db;
use crate::models::{UpdateUserPayload, User};
use anyhow::anyhow;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserCredentials {
    pub id: Uuid,
    pub username: String,
    pub role: String,
    pub password_hash: Option<String>,
    pub is_active: bool,
    pub auth_subject_id: Option<String>,
}

impl Db {
    pub async fn create_user(
        &self,
        username: &str,
        email: &str,
        password_hash: Option<&str>,
        role: &str,
        is_active: bool,
    ) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        let query =
            "INSERT INTO users (id, username, email, password_hash, role, is_active, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, NOW())";

        let result = sqlx::query(query)
            .bind(new_id)
            .bind(username)
            .bind(email)
            .bind(password_hash)
            .bind(role)
            .bind(is_active)
            .execute(&self.pool)
            .await;

        match result {
            Ok(_) => Ok(new_id),
            Err(err) => Err(map_user_db_error(err)),
        }
    }

    pub async fn create_user_with_subject(
        &self,
        username: &str,
        email: &str,
        auth_subject_id: Option<&str>,
        password_hash: Option<&str>,
        role: &str,
    ) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        let query = "INSERT INTO users (id, username, email, auth_subject_id, password_hash, role, is_active, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, TRUE, NOW())";

        let result = sqlx::query(query)
            .bind(new_id)
            .bind(username)
            .bind(email)
            .bind(auth_subject_id)
            .bind(password_hash)
            .bind(role)
            .execute(&self.pool)
            .await;

        match result {
            Ok(_) => Ok(new_id),
            Err(err) => Err(map_user_db_error(err)),
        }
    }

    pub async fn get_user_by_username(
        &self,
        username: &str,
    ) -> Result<Option<UserCredentials>, anyhow::Error> {
        let user = sqlx::query_as::<_, UserCredentials>(
            "SELECT id, username, role, password_hash, is_active, auth_subject_id FROM users WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_user_by_email(
        &self,
        email: &str,
    ) -> Result<Option<UserCredentials>, anyhow::Error> {
        let user = sqlx::query_as::<_, UserCredentials>(
            "SELECT id, username, role, password_hash, is_active, auth_subject_id FROM users WHERE LOWER(email) = LOWER($1)",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_user_by_id(&self, id: Uuid) -> Result<Option<UserCredentials>, anyhow::Error> {
        let user = sqlx::query_as::<_, UserCredentials>(
            "SELECT id, username, role, password_hash, is_active, auth_subject_id FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_user_by_auth_subject_id(
        &self,
        subject: &str,
    ) -> Result<Option<UserCredentials>, anyhow::Error> {
        let user = sqlx::query_as::<_, UserCredentials>(
            "SELECT id, username, role, password_hash, is_active, auth_subject_id FROM users WHERE auth_subject_id = $1",
        )
        .bind(subject)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn link_auth_subject_id(
        &self,
        user_id: Uuid,
        subject: &str,
    ) -> Result<bool, anyhow::Error> {
        let res = sqlx::query(
            "UPDATE users SET auth_subject_id = $1 WHERE id = $2 AND auth_subject_id IS NULL",
        )
        .bind(subject)
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(map_user_db_error)?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn update_user_password_hash(
        &self,
        id: Uuid,
        password_hash: &str,
    ) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
            .bind(password_hash)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn list_users(&self) -> Result<Vec<User>, anyhow::Error> {
        let users = sqlx::query_as::<_, User>(
            "SELECT id, username, email, auth_subject_id, role, is_active, created_at \
             FROM users ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(users)
    }

    pub async fn get_user(&self, id: Uuid) -> Result<Option<User>, anyhow::Error> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, username, email, auth_subject_id, role, is_active, created_at \
             FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(user)
    }

    pub async fn update_user(
        &self,
        id: Uuid,
        payload: UpdateUserPayload,
        password_hash: Option<String>,
    ) -> Result<bool, anyhow::Error> {
        let mut query = String::from("UPDATE users SET ");
        let mut updates = Vec::new();
        let mut param_idx = 1;

        if payload.username.is_some() {
            updates.push(format!("username = ${param_idx}"));
            param_idx += 1;
        }
        if payload.email.is_some() {
            updates.push(format!("email = ${param_idx}"));
            param_idx += 1;
        }
        if payload.role.is_some() {
            updates.push(format!("role = ${param_idx}"));
            param_idx += 1;
        }
        if payload.is_active.is_some() {
            updates.push(format!("is_active = ${param_idx}"));
            param_idx += 1;
        }
        if password_hash.is_some() {
            updates.push(format!("password_hash = ${param_idx}"));
            param_idx += 1;
        }

        if updates.is_empty() {
            return Ok(true);
        }

        query.push_str(&updates.join(", "));
        query.push_str(&format!(" WHERE id = ${param_idx}"));

        let mut q = sqlx::query(sqlx::AssertSqlSafe(query));
        if let Some(username) = payload.username {
            q = q.bind(username);
        }
        if let Some(email) = payload.email {
            q = q.bind(email);
        }
        if let Some(role) = payload.role {
            q = q.bind(role);
        }
        if let Some(is_active) = payload.is_active {
            q = q.bind(is_active);
        }
        if let Some(hash) = password_hash {
            q = q.bind(hash);
        }
        q = q.bind(id);

        let res = q.execute(&self.pool).await.map_err(map_user_db_error)?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn delete_user(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn active_admin_count(&self) -> Result<i64, anyhow::Error> {
        let row: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM users WHERE role = 'ADMIN' AND is_active = TRUE")
                .fetch_one(&self.pool)
                .await?;
        Ok(row.0)
    }
}

pub fn map_user_db_error(err: sqlx::Error) -> anyhow::Error {
    if let sqlx::Error::Database(db_err) = &err {
        if db_err.code().as_deref() == Some("23505") {
            let constraint = db_err.constraint().unwrap_or("");
            let msg = db_err.message();
            if constraint.contains("users_username_key")
                || msg.contains("users_username_key")
                || msg.contains("users.username")
            {
                return anyhow!("Username already exists");
            }
            if constraint.contains("users_email_key")
                || msg.contains("users_email_key")
                || msg.contains("users.email")
            {
                return anyhow!("Email already exists");
            }
            if constraint.contains("users_auth_subject_id_key")
                || msg.contains("users_auth_subject_id_key")
                || msg.contains("users.auth_subject_id")
            {
                return anyhow!("OIDC subject ID already linked");
            }
        }
    }
    err.into()
}
