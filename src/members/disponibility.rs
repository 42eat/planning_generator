use anyhow::{anyhow, Result};
use serde::Deserialize;
use std::{collections::HashSet, fs::File};

use crate::members::raw_members::MemberCsv;

use crate::consts::{DISPONIBILITY_CSV_FILE, MEMBERS_LIST_CSV_FILE};

#[derive(Debug, Deserialize)]
pub struct Disponibility {
    pub login: String,

    pub nombre_de_shifts_souhaite: u8,

    pub lundi_midi: String,
    pub lundi_soir: String,
    pub mardi_midi: String,
    pub mardi_soir: String,
    pub mercredi_midi: String,
    pub mercredi_soir: String,
    pub jeudi_midi: String,
    pub jeudi_soir: String,
    pub vendredi_midi: String,
    pub vendredi_soir: String,
    pub samedi_midi: String,
    pub samedi_soir: String,
    pub dimanche_midi: String,
    pub dimanche_soir: String,
}

pub fn disponibilities(raw_members: Vec<MemberCsv>) -> Result<Vec<Disponibility>> {
    let members_logins = raw_members
        .into_iter()
        .map(|m| m.login)
        .collect::<HashSet<_>>();
    let mut logins_in_disponibilities = HashSet::new();

    csv::Reader::from_reader(File::open(DISPONIBILITY_CSV_FILE)?)
        .deserialize()
        .try_fold(Vec::new(), |mut acc, elem| {
            let mut disponibility: Disponibility = elem?;

            disponibility.login = disponibility.login.trim().to_lowercase();

            if !members_logins.contains(&disponibility.login) {
                return Err(anyhow!(
                    "{} is present in {DISPONIBILITY_CSV_FILE} but not in {MEMBERS_LIST_CSV_FILE}",
                    disponibility.login
                ));
            }

            if !logins_in_disponibilities.insert(disponibility.login.clone()) {
                return Err(anyhow!(
                    "{} is duplicated in {DISPONIBILITY_CSV_FILE}",
                    disponibility.login
                ));
            }

            acc.push(disponibility);
            Ok(acc)
        })
}
