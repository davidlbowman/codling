#[derive(Clone)]
pub struct Address {
    pub street: String,
    pub city: String,
}

#[derive(Clone)]
pub struct Parcel {
    pub to: Address,
    pub grams: u32,
}

fn label_for(address: Address) -> String {
    format!("{}\n{}", address.street, address.city)
}

fn is_heavy(parcel: &Parcel) -> bool {
    parcel.grams > 20_000
}

pub fn labels(parcels: &[Parcel]) -> Vec<String> {
    parcels.iter().map(|parcel| label_for(parcel.to.clone())).collect() //~
}

pub fn heavy(parcels: Vec<Parcel>) -> Vec<Parcel> {
    let mut result = vec![];
    for parcel in parcels {
        if is_heavy(&parcel.clone()) { //~
            result.push(parcel);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints() {
        let home = Address { street: "Elm 1".to_string(), city: "Ghent".to_string() };
        assert_eq!(label_for(home.clone()), "Elm 1\nGhent");
    }
}
