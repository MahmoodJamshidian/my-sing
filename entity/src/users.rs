use std::sync::LazyLock;
use sea_orm::entity::prelude::*;
use sea_orm::Set;
use chrono::{DateTime, Utc};
use async_trait::async_trait;
use fancy_regex::Regex;
use argon2::{
    Argon2,
    password_hash::{
        phc::PasswordHash,
        PasswordHasher,
        PasswordVerifier,
    },
};

type DateTimeUtc = DateTime<Utc>;

static USERNAME_REGEX: LazyLock<Regex> =
    LazyLock::new(
        || Regex::new(
            r"^[a-zA-Z0-9_]{5,32}$"
        ).unwrap()
    );

static PASSWORD_REGEX: LazyLock<Regex> =
    LazyLock::new(
        || Regex::new(
            r"^(?=.*[a-z])(?=.*[A-Z])(?=.*[0-9])(?=.*[!-\/:-@\[-`{-~])[!-~]{8,128}$"
        ).unwrap()
    );

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,

    #[sea_orm(unique, column_type = "String(StringLen::N(32))")]
    pub username: String,

    #[sea_orm(column_type = "String(StringLen::N(50))")]
    pub first_name: String,

    #[sea_orm(column_type = "String(StringLen::N(50))")]
    pub last_name: String,

    #[sea_orm(column_type = "String(StringLen::N(255))")]
    pub password_hash: String,

    pub created_at: DateTimeUtc,
    pub updated_at: Option<DateTimeUtc>,
}

impl Model {
    pub fn verify_password(
        &self,
        password: &str,
    ) -> Result<(), argon2::password_hash::Error> {

        let parsed_hash: PasswordHash = PasswordHash::new(&self.password_hash)?;

        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
    }
}

impl ActiveModel {
    pub fn set_username(
        &mut self,
        username: &str,
    ) -> Result<(), String> {
        if !USERNAME_REGEX.is_match(username).unwrap_or(false) {
            return Err(
                "Username must contain 5 to 30 characters (letters, numbers, and underscores only)".to_string()
            );
        }

        self.username = Set(username.to_string());

        Ok(())
    }

    pub fn set_password(
        &mut self,
        password: &str,
    ) -> Result<(), String> {
        if !PASSWORD_REGEX.is_match(password).unwrap_or(false) {
            return Err("Enter a secure password that is longer than 8 characters".to_string());
        }

        let hash: String = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(|e| e.to_string())?
            .to_string();

        self.password_hash = Set(hash);

        Ok(())
    }
}

#[async_trait]
impl ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        Self {
            created_at: Set(Utc::now()),
            ..Default::default()
        }
    }

    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if self.username.is_set() && !USERNAME_REGEX.is_match(self.username.as_ref()).unwrap_or(false) {
            return Err(DbErr::Custom("Invalid username".to_string()));
        }

        if insert && self.created_at.is_not_set() {
            self.created_at = Set(Utc::now());
        }

        if !insert {
            self.updated_at = Set(Some(Utc::now()));
        }

        Ok(self)
    }
}