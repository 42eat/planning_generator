use anyhow::{anyhow, Result};
use std::{collections::HashSet, fs::File};

use serde::Deserialize;

use crate::consts::MEMBERS_LIST_CSV_FILE;

#[derive(Debug, Deserialize)]
pub struct MemberCsv {
    pub login: String,
    pub role: String,
}

pub fn raw_members() -> Result<Vec<MemberCsv>> {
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

            Ok(member)
        })
        .collect()
}
