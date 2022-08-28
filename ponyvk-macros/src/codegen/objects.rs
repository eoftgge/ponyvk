#[macro_export]
macro_rules! create_objects {
    (
        $(
            struct $struct_name:tt {
                $(
                    $param_name:tt: $param_ty:ty
                ),*
            }
        ),*
        $(
            enum $enum_name:tt {
                $(
                    $enum_variant:tt
                ),*
            }
        ),*
    ) => {};
}

/*
create_objects!(
    struct Object {
        random_id: required i64,
        events: optional i64
    },
    enum Enum {
        Fuck,
        NotFuck
    }
);
*/
