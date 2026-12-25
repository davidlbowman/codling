// needs: postgres
use postgres::{Client, Error, NoTls};

pub struct Patient {
    pub id: i32,
    pub name: String,
    pub ward: Option<String>,
}

pub fn connect(host: &str) -> Result<Client, Error> {
    let settings = format!("host={host} user=clinic");
    Client::connect(&settings, NoTls) //~
}

pub fn in_ward(client: &mut Client, ward: &str) -> Result<Vec<Patient>, Error> {
    let mut patients = Vec::new();
    for row in client.query("SELECT id, name, ward FROM patient WHERE ward = $1", &[&ward])? { //~
        patients.push(Patient { id: row.get(0), name: row.get(1), ward: row.get(2) }); //?
    }
    Ok(patients)
}

pub fn discharge(client: &mut Client, patient: &mut Patient) -> Result<(), Error> {
    client.execute("UPDATE patient SET ward = NULL WHERE id = $1", &[&patient.id])?; //~
    patient.ward = None;
    Ok(())
}

pub fn label(patient: &Patient) -> String {
    match &patient.ward {
        Some(ward) => format!("{} ({ward})", patient.name),
        None => patient.name.clone(),
    }
}
