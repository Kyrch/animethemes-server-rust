use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::content::Theme;
use crate::policies::has_any_role;

pub struct ThemePolicy;

#[policy]
impl ThemePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _theme: &Theme) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _theme: &Theme) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _theme: &Theme) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}
