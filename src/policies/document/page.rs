use std::str::FromStr;

use laravel::auth::{Access, policy};

use crate::enums::document::PageRoleType;
use crate::models::auth::{Roles, User};
use crate::models::document::{Page, PageRole};
use crate::policies::has_any_role;

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(user: Option<&User>, _page: &Page, page_roles: &[PageRole]) -> Access {
        if !page_roles.iter().any(|pivot| pivot.r#type == PageRoleType::Viewer) {
            return Access::allow();
        }

        if page_roles.iter().any(|pivot| !pivot.role.is_loaded()) {
            return Access::deny_as_not_found();
        }

        if let Some(user) = user
            && has_any_role(
                &user.roles,
                &page_roles
                    .iter()
                    .filter_map(|page_role| Roles::from_str(&page_role.role.name).ok())
                    .collect::<Vec<_>>(),
            )
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn create(user: &User) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _page: &Page, _page_roles: &[PageRole]) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _page: &Page, _page_roles: &[PageRole]) -> Access {
        let has_role = has_any_role(&user.roles, &[Roles::Admin]);

        if has_role {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}
