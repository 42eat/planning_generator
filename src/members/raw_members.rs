use anyhow::{anyhow, Result};
use std::{collections::HashSet, fs::File};

use serde::Deserialize;

use crate::consts::{BARTENDER_ROLES, MEMBERS_LIST_CSV_FILE, NON_BARTENDER_ROLES};

#[derive(Debug, Deserialize)]
pub struct MemberCsv {
    pub login: String,
    pub role: String,
}

pub fn raw_members() -> Result<Vec<MemberCsv>> {
    let roles = BARTENDER_ROLES
        .iter()
        .chain(NON_BARTENDER_ROLES.iter())
        .copied()
        .collect::<HashSet<_>>();

    let mut logins = HashSet::new();

    csv::Reader::from_reader(File::open(MEMBERS_LIST_CSV_FILE)?)
        .deserialize()
        .map(|elem| {
            let mut member: MemberCsv = elem?;

            member.login = member.login.trim().to_lowercase();
            if !logins.insert(member.login.clone()) {
                return Err(anyhow!(
                    "{} is duplicated in {MEMBERS_LIST_CSV_FILE}",
                    member.login
                ));
            }

            member.role = member.role.trim().to_lowercase();
            if !roles.contains(member.role.as_str()) {
                return Err(anyhow!(
                    "{}'s role ({}) is invalid, check your {MEMBERS_LIST_CSV_FILE}\n\
                     If this role is valid add it in consts.rs BARTENDER_ROLES/NON_BARTENDER_ROLES",
                    member.login,
                    member.role,
                ));
            }

            Ok(member)
        })
        .collect()
}
