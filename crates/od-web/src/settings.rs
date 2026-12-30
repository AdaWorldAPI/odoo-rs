//! What the environment says. Each name starts with `ODOO_WEB_`, so nothing is
//! taken up that somebody set for another program. Without all of it the server
//! does not start: there is no page without a sign-in.

use std::fmt;
use std::path::PathBuf;

use a2ui_theme::ThemeInfo;

/// Where the variables of the sign-in start, `ODOO_WEB_OIDC_ISSUER` and the others
/// that [`web_login::Config::from_vars`] reads.
pub const PREFIX: &str = "ODOO_WEB_";
const DATABASE: &str = "ODOO_WEB_DATABASE";
const ROLES: &str = "ODOO_WEB_ROLES";
const FILESTORE: &str = "ODOO_WEB_FILESTORE";
const THEME: &str = "ODOO_WEB_THEME";

/// The superuser of Odoo, whom no rule holds.
const SUPERUSER: i32 = 1;

/// Which variable is wrong and why, never what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SettingsError {}

fn wrong(name: &str, why: &str) -> SettingsError {
    SettingsError(format!("{name} {why}"))
}

/// A role of the identity provider and the user of Odoo that whoever has it
/// is here. The role is a key, or an organization and a key, `<org>/<key>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub key: String,
    pub user: i32,
    /// Whether it may press the buttons of a move, and not only read.
    pub acts: bool,
}

impl Role {
    /// `held` is `<org>/<key>`, as the sign-in gives a role.
    #[must_use]
    pub fn is(&self, held: &str) -> bool {
        match self.key.contains('/') {
            true => self.key == held,
            false => held
                .rsplit_once('/')
                .is_some_and(|(_, key)| key == self.key),
        }
    }
}

pub struct Settings {
    pub login: web_login::Config,
    pub database: postgres::Config,
    pub roles: Vec<Role>,
    pub filestore: Option<PathBuf>,
    pub theme: ThemeInfo,
}

impl Settings {
    /// # Errors
    ///
    /// When something is missing or cannot be read.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Self, SettingsError> {
        let present = |name: &str| get(name).filter(|v| !v.trim().is_empty());
        let needed = |name| present(name).ok_or_else(|| wrong(name, "is not set"));
        let login = web_login::Config::from_vars(PREFIX, &get)
            .map_err(|e| SettingsError(e.to_string()))?
            .ok_or_else(|| wrong("ODOO_WEB_OIDC_ISSUER", "is not set"))?;
        let database = needed(DATABASE)?
            .trim()
            .parse()
            .map_err(|_| wrong(DATABASE, "is no connection string"))?;
        let theme = a2ui_theme::default_theme(&get, THEME)
            .map_err(|_| wrong(THEME, "names no theme of a2ui-theme"))?;
        Ok(Self {
            login,
            database,
            roles: roles(&needed(ROLES)?)?,
            filestore: present(FILESTORE).map(PathBuf::from),
            theme,
        })
    }
}

/// What a role has behind its user that may also act.
const ACTS: &str = "+act";

/// `<role>=<user id>` or `<role>=<user id>+act`, with commas between them.
fn roles(text: &str) -> Result<Vec<Role>, SettingsError> {
    let role = |item: &str| {
        let (key, user) = item
            .split_once('=')
            .ok_or_else(|| wrong(ROLES, "has an item without `=`"))?;
        let user = user.trim();
        let (user, acts) = match user.strip_suffix(ACTS) {
            Some(user) => (user, true),
            None => (user, false),
        };
        let (key, user) = (key.trim(), user.trim().parse());
        let user = user.map_err(|_| wrong(ROLES, "has a user that is no id"))?;
        let plain = |part: &str| !part.is_empty() && !part.contains(['*', ' ', '\t']);
        if key.matches('/').count() > 1 || !key.split('/').all(plain) {
            return Err(wrong(ROLES, "has a role that is no key"));
        }
        if user <= SUPERUSER {
            return Err(wrong(ROLES, "names the superuser, whom no rule holds"));
        }
        Ok(Role {
            key: key.to_owned(),
            user,
            acts,
        })
    };
    text.split(',').map(role).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [(&str, &str); 5] = [
        ("ODOO_WEB_OIDC_ISSUER", "https://idp.example.test"),
        ("ODOO_WEB_OIDC_CLIENT_ID", "odoo"),
        (
            "ODOO_WEB_OIDC_REDIRECT_URL",
            "https://odoo.example.test/auth/callback",
        ),
        (DATABASE, "postgres://odoo@db/odoo"),
        (ROLES, "books=2, 77/audit=5"),
    ];

    fn with(name: &str, value: Option<&str>) -> Result<Settings, SettingsError> {
        Settings::from_vars(|asked| match asked == name {
            true => value.map(str::to_owned),
            false => {
                let known = ALL.iter().find(|(known, _)| *known == asked);
                known.map(|(_, value)| (*value).to_owned())
            }
        })
    }

    #[test]
    fn everything_is_needed_and_a_wrong_value_is_not_repeated() {
        let settings = with("", None).expect("it is complete");
        assert_eq!(settings.roles.len(), 2);
        assert_eq!(settings.theme.key, "brand");
        for (name, _) in ALL {
            let e = with(name, None).err().expect("it is needed").to_string();
            assert!(e.contains(name), "{e}");
        }
        for (name, value) in [
            (DATABASE, "secret nonsense"),
            (THEME, "secret"),
            (ROLES, "secret"),
            (ROLES, "secret=x"),
            (ROLES, "=2"),
            (ROLES, "books=2+secret"),
            (ROLES, "books=2+act+act"),
            (ROLES, "*=2"),
            (ROLES, "a/b/secret=2"),
            (ROLES, "books=2,"),
        ] {
            let e = with(name, Some(value)).err().expect(value).to_string();
            assert!(e.contains(name) && !e.contains("secret"), "{e}");
        }
    }

    #[test]
    fn nobody_reads_as_the_superuser() {
        assert!(with(ROLES, Some("books=1")).is_err());
        assert!(with(ROLES, Some("books=0")).is_err());
        assert!(with(ROLES, Some("books=1+act")).is_err());
    }

    #[test]
    fn a_role_only_reads_unless_it_is_said() {
        let settings = with(ROLES, Some("books=2+act, audit=2")).expect("it is complete");
        let acts: Vec<bool> = settings.roles.iter().map(|role| role.acts).collect();
        assert_eq!(acts, [true, false]);
    }

    #[test]
    fn a_role_is_held_in_any_organization_unless_it_names_one() {
        let settings = with("", None).expect("it is complete");
        let [any, one] = &settings.roles[..] else {
            panic!("two roles")
        };
        assert!(any.is("1/books") && any.is("77/books") && !any.is("77/audit"));
        assert!(one.is("77/audit") && !one.is("1/audit") && !one.is("audit"));
    }
}
