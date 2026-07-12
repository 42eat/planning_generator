use std::collections::HashSet;

use crate::members::raw_members::MemberCsv;

pub type Login = String;

pub fn bartenders(raw_members: &[MemberCsv]) -> HashSet<Login> {
    let bartender_roles = ["bartender", "coordinateur", "fondateur", "président"]
        .into_iter()
        .collect::<HashSet<&'static str>>();

    raw_members
        .iter()
        .filter_map(|member| {
            let role = member.role.trim().to_lowercase();

            if bartender_roles.contains(role.as_str()) {
                Some(member.login.clone())
            } else {
                None
            }
        })
        .collect()
}
