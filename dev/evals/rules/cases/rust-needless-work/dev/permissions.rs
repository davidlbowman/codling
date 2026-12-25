use std::collections::BTreeSet;

pub struct Member {
    pub id: u32,
    pub admin: bool,
    pub groups: Vec<String>,
}

fn all_rights(member: &Member) -> BTreeSet<String> {
    println!("reading rights of {}", member.id);
    member.groups.iter().map(|group| group.to_lowercase()).collect()
}

pub fn may_edit(member: &Member, page: &str) -> bool {
    let rights = all_rights(member); //~
    if member.admin {
        return true;
    }
    rights.contains(page)
}

pub fn may_view(member: &Member, page: &str) -> bool {
    member.admin || all_rights(member).contains(page) //?
}

pub fn has_group(member: &Member, wanted: &str) -> bool {
    member.groups.iter().filter(|group| *group == wanted).collect::<Vec<_>>().len() > 0 //~
}
