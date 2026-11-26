use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime};
use native_api_1c::native_api_1c_core::{
    ffi::{connection::Connection, string_utils::os_string},
    interface::{AddInWrapper, ParamValue},
};
use native_api_1c_macro::AddIn;
use rstest::{fixture, rstest};

const RW_PROP_NAME: &str = "Property";
const RW_PROP_NAME_RU: &str = "Свойство";

const R_PROP_NAME: &str = "ReadOnlyProperty";
const R_PROP_NAME_RU: &str = "СвойствоТолькоЧтение";

const W_PROP_NAME: &str = "WriteOnlyProperty";
const W_PROP_NAME_RU: &str = "СвойствоТолькоЗапись";

const INVALID_PROP_NAME: &str = "InvalidProperty";

const START_VALUE: i32 = 42;
const NEW_VALUE: i32 = 24;

#[derive(AddIn)]
struct TestAddIn {
    #[add_in_con]
    connection: Arc<Option<&'static Connection>>,

    #[add_in_prop(ty = Int, name = RW_PROP_NAME, name_ru = RW_PROP_NAME_RU, readable, writable)]
    rw_property: i32,

    #[add_in_prop(ty = Int, name = R_PROP_NAME, name_ru = R_PROP_NAME_RU, readable)]
    r_property: i32,

    #[add_in_prop(ty = Int, name = W_PROP_NAME, name_ru = W_PROP_NAME_RU, writable)]
    w_property: i32,
}

#[fixture]
fn add_in() -> TestAddIn {
    TestAddIn {
        connection: Arc::new(None),
        rw_property: START_VALUE,
        r_property: START_VALUE,
        w_property: START_VALUE,
    }
}

#[rstest]
fn test_get_n_props(add_in: TestAddIn) {
    assert_eq!(add_in.get_n_props(), 3)
}

#[rstest]
#[case(RW_PROP_NAME, Some(0))]
#[case(RW_PROP_NAME_RU, Some(0))]
#[case(R_PROP_NAME, Some(1))]
#[case(R_PROP_NAME_RU, Some(1))]
#[case(W_PROP_NAME, Some(2))]
#[case(W_PROP_NAME_RU, Some(2))]
#[case(INVALID_PROP_NAME, None)]
fn test_find_prop(
    add_in: TestAddIn,
    #[case] prop_name: &str,
    #[case] prop_index: Option<usize>,
) {
    use native_api_1c::native_api_1c_core::ffi::string_utils::os_string_nil;

    assert_eq!(add_in.find_prop(&os_string_nil(prop_name)), prop_index);
}

#[rstest]
#[case(0, 0, Some(RW_PROP_NAME))]
#[case(0, 1, Some(RW_PROP_NAME_RU))]
#[case(0, 43, Some(RW_PROP_NAME_RU))]
#[case(1, 0, Some(R_PROP_NAME))]
#[case(1, 1, Some(R_PROP_NAME_RU))]
#[case(1, 43, Some(R_PROP_NAME_RU))]
#[case(2, 0, Some(W_PROP_NAME))]
#[case(2, 1, Some(W_PROP_NAME_RU))]
#[case(2, 43, Some(W_PROP_NAME_RU))]
fn test_get_prop_name(
    add_in: TestAddIn,
    #[case] prop_index: usize,
    #[case] name_index: usize,
    #[case] name: Option<&str>,
) {
    use native_api_1c::native_api_1c_core::ffi::string_utils::os_string_nil;

    let prop_name = add_in.get_prop_name(prop_index, name_index);
    assert_eq!(prop_name, name.map(os_string_nil));
}

#[rstest]
#[case(0, true)]
#[case(1, true)]
#[case(2, false)]
fn test_is_prop_readable(
    add_in: TestAddIn,
    #[case] prop_index: usize,
    #[case] readable: bool,
) {
    assert_eq!(add_in.is_prop_readable(prop_index), readable);
}

#[rstest]
#[case(0, true)]
#[case(1, false)]
#[case(2, true)]
fn test_is_prop_writable(
    add_in: TestAddIn,
    #[case] prop_index: usize,
    #[case] writable: bool,
) {
    assert_eq!(add_in.is_prop_writable(prop_index), writable);
}

#[rstest]
#[case(0, Some(START_VALUE))]
#[case(1, Some(START_VALUE))]
#[case(2, None)]
fn test_get_prop_val(
    add_in: TestAddIn,
    #[case] prop_i: usize,
    #[case] expected_value: Option<i32>,
) {
    let prop_value = add_in.get_prop_val(prop_i);
    match expected_value {
        Some(value) => {
            assert!(prop_value.is_ok());
            assert_eq!(prop_value.unwrap(), ParamValue::I32(value));
        }
        None => assert!(prop_value.is_err()),
    }
}

#[rstest]
#[case(0, Ok(()), |add_in: &TestAddIn| add_in.rw_property, NEW_VALUE)]
#[case(1, Err(()), |add_in: &TestAddIn| add_in.r_property, START_VALUE)]
#[case(2, Ok(()), |add_in: &TestAddIn| add_in.w_property, NEW_VALUE)]
fn test_set_prop_val(
    mut add_in: TestAddIn,
    #[case] prop_i: usize,
    #[case] expected_result: Result<(), ()>,
    #[case] value_getter: fn(&TestAddIn) -> i32,
    #[case] new_value: i32,
) {
    assert_eq!(
        add_in.set_prop_val(prop_i, ParamValue::I32(NEW_VALUE)),
        expected_result
    );
    assert_eq!(value_getter(&add_in), new_value);
}

#[derive(AddIn)]
struct TypedAddIn {
    #[add_in_con]
    connection: Arc<Option<&'static Connection>>,

    #[add_in_prop(ty = Bool, name = "Bool", name_ru = "Булево", readable, writable)]
    bool_property: bool,

    #[add_in_prop(ty = Float, name = "Float", name_ru = "Число", readable, writable)]
    float_property: f64,

    #[add_in_prop(ty = Str, name = "Str", name_ru = "Строка", readable, writable)]
    str_property: String,

    #[add_in_prop(ty = Date, name = "Date", name_ru = "Дата", readable, writable)]
    date_property: NaiveDateTime,

    #[add_in_prop(ty = Blob, name = "Blob", name_ru = "Двоичные", readable, writable)]
    blob_property: Vec<u8>,
}

#[cfg(test)]
fn date(year: i32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, 2, 28)
        .and_then(|date| date.and_hms_opt(12, 34, 56))
        .unwrap()
}

fn string_value(s: &str) -> ParamValue {
    ParamValue::String(os_string(s))
}

#[fixture]
fn typed_add_in() -> TypedAddIn {
    TypedAddIn {
        connection: Arc::new(None),
        bool_property: true,
        float_property: 1.5,
        str_property: "old".to_owned(),
        date_property: date(2024),
        blob_property: vec![1, 2, 3],
    }
}

#[rstest]
#[case::bool(0, ParamValue::Bool(true), ParamValue::Bool(false))]
#[case::float(1, ParamValue::F64(1.5), ParamValue::F64(-2.25))]
#[case::str(2, string_value("old"), string_value("новое"))]
#[case::str_empty(2, string_value("old"), string_value(""))]
#[case::date(
    3,
    ParamValue::Date(date(2024).into()),
    ParamValue::Date(date(1999).into())
)]
#[case::blob(4, ParamValue::Blob(vec![1, 2, 3]), ParamValue::Blob(vec![0, 255]))]
#[case::blob_empty(4, ParamValue::Blob(vec![1, 2, 3]), ParamValue::Blob(vec![]))]
fn test_typed_prop_round_trip(
    mut typed_add_in: TypedAddIn,
    #[case] prop_i: usize,
    #[case] initial: ParamValue,
    #[case] updated: ParamValue,
) {
    assert_eq!(typed_add_in.get_prop_val(prop_i), Ok(initial));
    assert_eq!(typed_add_in.set_prop_val(prop_i, updated.clone()), Ok(()));
    assert_eq!(typed_add_in.get_prop_val(prop_i), Ok(updated));
}

#[rstest]
fn test_typed_prop_rejects_other_type(
    mut typed_add_in: TypedAddIn,
    #[values(0, 1, 2, 3, 4)] prop_i: usize,
) {
    let before = typed_add_in.get_prop_val(prop_i);
    assert!(before.is_ok());

    for value in [ParamValue::Empty, ParamValue::I32(1)] {
        assert_eq!(typed_add_in.set_prop_val(prop_i, value), Err(()));
    }
    assert_eq!(typed_add_in.get_prop_val(prop_i), before);
}

#[rstest]
fn test_unknown_prop_is_an_error(mut typed_add_in: TypedAddIn) {
    assert_eq!(typed_add_in.get_prop_val(5), Err(()));
    assert_eq!(
        typed_add_in.set_prop_val(5, ParamValue::Bool(true)),
        Err(())
    );
}
