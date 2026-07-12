use std::collections::HashSet;

use crate::{consts::BARTENDER_ROLES, members::raw_members::MemberCsv};

pub type Login = String;

pub fn bartenders(raw_members: &[MemberCsv]) -> HashSet<Login> {
    let bartender_roles = BARTENDER_ROLES
        .iter()
        .copied()
        .collect::<HashSet<&'static str>>();

    raw_members
        .iter()
        .filter_map(|member| {
            if bartender_roles.contains(member.role.as_str()) {
                Some(member.login.clone())
            } else {
                None
            }
        })
        .collect()
}
