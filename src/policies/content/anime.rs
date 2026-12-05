use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::content::{Anime, Series, Studio};
use crate::policies::has_any_role;

pub struct AnimePolicy;

#[policy]
impl AnimePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _anime: &Anime) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _anime: &Anime) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _anime: &Anime) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn attach_series(user: &User) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn update_series(user: &User, _anime: &Anime, _series: &Series) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn detach_series(user: &User, _anime: &Anime, _series: &Series) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn attach_studio(user: &User) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn update_studio(user: &User, _anime: &Anime, _studio: &Studio) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn detach_studio(user: &User, _anime: &Anime, _studio: &Studio) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}
