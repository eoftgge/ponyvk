use convert_case::{Case, Casing};

// JOJO REFERENCE?
pub fn get_ty_from_reference(reference: String) -> String {
    let vec = reference
        .split('/')
        .map(|x| x.to_string())
        .collect::<Vec<_>>();
    vec.last().unwrap().to_case(Case::Pascal)
}
