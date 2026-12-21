#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Admin,
}

impl Role {
    pub fn from_database(value: &str) -> Self {
        if value.eq_ignore_ascii_case("admin") {
            Self::Admin
        } else {
            Self::User
        }
    }
}

pub fn can_manage_owned_resource(role: Role, owner_id: &str, actor_id: &str) -> bool {
    role == Role::Admin || owner_id == actor_id
}
