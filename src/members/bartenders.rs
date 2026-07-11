use anyhow::{Result, anyhow};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs::File;

pub type Login = String;

const MEMBERS_LIST_CSV_FILE: &str = "members_list.csv";

#[derive(Debug, Deserialize)]
struct MemberCsv {
    login: String,
    role: String,
}

pub fn bartenders() -> Result<HashSet<Login>> {
    let bartender_roles = ["bartender", "coordinateur", "fondateur", "président"]
        .into_iter()
        .collect::<HashSet<&'static str>>();

    let mut logins = HashSet::new();

    csv::Reader::from_reader(File::open(MEMBERS_LIST_CSV_FILE)?)
        .deserialize()
        .try_fold(HashSet::new(), |mut acc, elem| {
            let member: MemberCsv = elem?;

            let login = member.login.trim().to_lowercase();

            if !logins.insert(login.clone()) {
                return Err(anyhow!(
                    "{} is duplicated in {MEMBERS_LIST_CSV_FILE}",
                    login
                ));
            }

            let role = member.role.trim().to_lowercase();
            if bartender_roles.contains(role.as_str()) {
                acc.insert(login);
            }

            Ok(acc)
        })
}
