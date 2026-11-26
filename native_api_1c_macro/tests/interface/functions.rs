use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime};
use native_api_1c::native_api_1c_core::{
    ffi::{connection::Connection, string_utils::os_string},
    interface::{AddInWrapper, ParamValue, ParamValues},
};
use native_api_1c_macro::AddIn;
use rstest::{fixture, rstest};

const DEFAULT_VALUE: i32 = 12;
const OUT_STR: &str = "world";

const FUNCTION_NAME_EN: &str = "Function";
const FUNCTION_NAME_RU: &str = "Функция";

const PROCEDURE_NAME_EN: &str = "Procedure";
const PROCEDURE_NAME_RU: &str = "Процедура";

const OUT_FUNCTION_NAME_EN: &str = "OutFunction";
const OUT_FUNCTION_NAME_RU: &str = "ВыводФункция";

const INVALID_NAME: &str = "Invalid";

#[derive(AddIn)]
struct TestAddIn {
    #[add_in_con]
    connection: Arc<Option<&'static Connection>>,

    pub storage: i32,

    #[add_in_func(name = FUNCTION_NAME_EN, name_ru = FUNCTION_NAME_RU)]
    #[arg(ty = Int)]
    #[arg(ty = Int, default = DEFAULT_VALUE)]
    #[returns(ty = Int, result)]
    pub function: fn(&Self, i32, i32) -> Result<i32, ()>,

    #[add_in_func(name = PROCEDURE_NAME_EN, name_ru = PROCEDURE_NAME_RU)]
    #[arg(ty = Int)]
    #[arg(ty = Int, default = DEFAULT_VALUE)]
    pub procedure: fn(&mut Self, i32, i32),

    #[add_in_func(name = OUT_FUNCTION_NAME_EN, name_ru = OUT_FUNCTION_NAME_RU)]
    #[arg(ty = Str, as_out, default = OUT_STR)]
    pub out_function: fn(&mut String),
}

#[fixture]
fn add_in() -> TestAddIn {
    TestAddIn {
        connection: Arc::new(None),
        storage: 0,
        function: |addin, a, b| Ok(a + b + addin.storage),
        procedure: |addin, a, b| {
            addin.storage = a + b;
        },
        out_function: |out_str| {
            *out_str = format!("Hello, {out_str}!");
        },
    }
}

#[rstest]
fn test_get_n_methods(add_in: TestAddIn) {
    assert_eq!(add_in.get_n_methods(), 3)
}

#[rstest]
#[case(FUNCTION_NAME_EN, Some(0))]
#[case(FUNCTION_NAME_RU, Some(0))]
#[case(PROCEDURE_NAME_EN, Some(1))]
#[case(PROCEDURE_NAME_RU, Some(1))]
#[case(OUT_FUNCTION_NAME_EN, Some(2))]
#[case(OUT_FUNCTION_NAME_RU, Some(2))]
#[case(INVALID_NAME, None)]
fn test_find_method(
    add_in: TestAddIn,
    #[case] name: &str,
    #[case] expected: Option<usize>,
) {
    use native_api_1c::native_api_1c_core::ffi::string_utils::os_string_nil;

    assert_eq!(add_in.find_method(&os_string_nil(name)), expected);
}

#[rstest]
#[case(0, 0, Some(FUNCTION_NAME_EN))]
#[case(0, 1, Some(FUNCTION_NAME_RU))]
#[case(0, 42, Some(FUNCTION_NAME_RU))]
#[case(1, 0, Some(PROCEDURE_NAME_EN))]
#[case(1, 1, Some(PROCEDURE_NAME_RU))]
#[case(1, 42, Some(PROCEDURE_NAME_RU))]
#[case(2, 0, Some(OUT_FUNCTION_NAME_EN))]
#[case(2, 1, Some(OUT_FUNCTION_NAME_RU))]
#[case(2, 42, Some(OUT_FUNCTION_NAME_RU))]
#[case(3, 0, None)]
fn test_get_method_name(
    add_in: TestAddIn,
    #[case] method_i: usize,
    #[case] alias_i: usize,
    #[case] expected: Option<&str>,
) {
    use native_api_1c::native_api_1c_core::ffi::string_utils::os_string_nil;

    assert_eq!(
        add_in.get_method_name(method_i, alias_i),
        expected.map(os_string_nil)
    );
}

#[rstest]
#[case(0, 2)]
#[case(1, 2)]
#[case(2, 1)]
#[case(3, 0)]
fn test_get_n_params(
    add_in: TestAddIn,
    #[case] method_i: usize,
    #[case] n_params: usize,
) {
    assert_eq!(add_in.get_n_params(method_i), n_params);
}

/// String values handed to the platform end with a NUL only on Windows
fn platform_value(s: &str) -> Vec<u16> {
    let mut units: Vec<u16> = s.encode_utf16().collect();
    if cfg!(windows) {
        units.push(0);
    }
    units
}

#[rstest]
#[case(0, 0, None)]
#[case(0, 1, Some(ParamValue::I32(DEFAULT_VALUE)))]
#[case(0, 42, None)]
#[case(1, 0, None)]
#[case(1, 1, Some(ParamValue::I32(DEFAULT_VALUE)))]
#[case(1, 42, None)]
#[case(2, 0, Some(ParamValue::String(platform_value(OUT_STR))))]
#[case(2, 42, None)]
#[case(3, 0, None)]
fn test_get_param_def_value(
    add_in: TestAddIn,
    #[case] method_i: usize,
    #[case] param_i: usize,
    #[case] expected: Option<ParamValue>,
) {
    assert_eq!(add_in.get_param_def_value(method_i, param_i), expected);
}

#[rstest]
#[case(0, true)]
#[case(1, false)]
#[case(2, false)]
#[case(3, false)]
fn test_has_ret_val(
    add_in: TestAddIn,
    #[case] method_i: usize,
    #[case] has_ret_val: bool,
) {
    assert_eq!(add_in.has_ret_val(method_i), has_ret_val);
}

#[rstest]
fn test_call_function(mut add_in: TestAddIn) {
    let a = ParamValue::I32(1);
    let b = ParamValue::I32(2);
    let mut params = ParamValues::new(vec![a, b]);

    let result = add_in.call_as_func(0, &mut params);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), ParamValue::I32(1 + 2 + add_in.storage));

    let result = add_in.call_as_proc(0, &mut params);
    assert!(result.is_ok());
}

#[rstest]
fn test_call_procedure(mut add_in: TestAddIn) {
    let a = ParamValue::I32(1);
    let b = ParamValue::I32(2);
    let mut params = ParamValues::new(vec![a, b]);

    let result = add_in.call_as_func(1, &mut params);
    assert!(result.is_err());

    let result = add_in.call_as_proc(1, &mut params);
    assert!(result.is_ok());
    assert_eq!(add_in.storage, 1 + 2);
}

#[rstest]
fn test_call_out_function(mut add_in: TestAddIn) {
    let out_str = os_string("1C");
    let mut params = ParamValues::new(vec![ParamValue::String(out_str)]);

    let result = add_in.call_as_func(2, &mut params);
    assert!(result.is_err());

    let result = add_in.call_as_proc(2, &mut params);
    assert!(result.is_ok());
    assert_eq!(params[0], ParamValue::String(os_string("Hello, 1C!")));
}

#[derive(AddIn)]
struct StringReturnAddIn {
    #[add_in_con]
    connection: Arc<Option<&'static Connection>>,

    #[add_in_func(name = FUNCTION_NAME_EN, name_ru = FUNCTION_NAME_RU)]
    #[returns(ty = Str)]
    pub greet: fn(&Self) -> String,
}

#[rstest]
fn test_call_function_returns_platform_string() {
    let mut add_in = StringReturnAddIn {
        connection: Arc::new(None),
        greet: |_| "Hello, 1C!".to_owned(),
    };

    let result = add_in.call_as_func(0, &mut ParamValues::new(Vec::new()));

    assert_eq!(result, Ok(ParamValue::String(platform_value("Hello, 1C!"))));
}

/// Every function copies its input into the out parameter and returns it,
/// or `Err(())` when `fail` is set
#[derive(AddIn)]
struct TypedAddIn {
    #[add_in_con]
    connection: Arc<Option<&'static Connection>>,

    fail: bool,

    #[add_in_func(name = "Bool", name_ru = "Булево")]
    #[arg(ty = Bool)]
    #[arg(ty = Bool, as_out)]
    #[returns(ty = Bool, result)]
    pub echo_bool: fn(&Self, bool, &mut bool) -> Result<bool, ()>,

    #[add_in_func(name = "Int", name_ru = "Целое")]
    #[arg(ty = Int)]
    #[arg(ty = Int, as_out)]
    #[returns(ty = Int, result)]
    pub echo_int: fn(&Self, i32, &mut i32) -> Result<i32, ()>,

    #[add_in_func(name = "Float", name_ru = "Число")]
    #[arg(ty = Float)]
    #[arg(ty = Float, as_out)]
    #[returns(ty = Float, result)]
    pub echo_float: fn(&Self, f64, &mut f64) -> Result<f64, ()>,

    #[add_in_func(name = "Str", name_ru = "Строка")]
    #[arg(ty = Str)]
    #[arg(ty = Str, as_out)]
    #[returns(ty = Str, result)]
    pub echo_str: fn(&Self, String, &mut String) -> Result<String, ()>,

    #[add_in_func(name = "Date", name_ru = "Дата")]
    #[arg(ty = Date)]
    #[arg(ty = Date, as_out)]
    #[returns(ty = Date, result)]
    pub echo_date: fn(
        &Self,
        NaiveDateTime,
        &mut NaiveDateTime,
    ) -> Result<NaiveDateTime, ()>,

    #[add_in_func(name = "Blob", name_ru = "Двоичные")]
    #[arg(ty = Blob)]
    #[arg(ty = Blob, as_out)]
    #[returns(ty = Blob, result)]
    #[expect(
        clippy::type_complexity,
        reason = "`AddIn` requires a bare `fn` type, so an alias cannot be used"
    )]
    pub echo_blob: fn(&Self, Vec<u8>, &mut Vec<u8>) -> Result<Vec<u8>, ()>,

    #[add_in_func(name = "Check", name_ru = "Проверить")]
    #[returns(result)]
    pub check: fn(&Self) -> Result<(), ()>,
}

const N_ECHO_FUNCTIONS: usize = 6;
const CHECK_METHOD: usize = N_ECHO_FUNCTIONS;

fn echo<T: Clone>(add_in: &TypedAddIn, input: T, out: &mut T) -> Result<T, ()> {
    *out = input.clone();
    if add_in.fail { Err(()) } else { Ok(input) }
}

#[fixture]
fn typed_add_in() -> TypedAddIn {
    TypedAddIn {
        connection: Arc::new(None),
        fail: false,
        echo_bool: echo,
        echo_int: echo,
        echo_float: echo,
        echo_str: echo,
        echo_date: echo,
        echo_blob: echo,
        check: |add_in| if add_in.fail { Err(()) } else { Ok(()) },
    }
}

#[cfg(test)]
fn date(year: i32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, 2, 28)
        .and_then(|date| date.and_hms_opt(12, 34, 56))
        .unwrap()
}

fn string_param(s: &str) -> ParamValue {
    ParamValue::String(os_string(s))
}

#[rstest]
#[case::bool(
    0,
    ParamValue::Bool(true),
    ParamValue::Bool(false),
    ParamValue::Bool(true)
)]
#[case::int(1, ParamValue::I32(7), ParamValue::I32(0), ParamValue::I32(7))]
#[case::float(
    2,
    ParamValue::F64(-2.25),
    ParamValue::F64(0.0),
    ParamValue::F64(-2.25)
)]
#[case::str(
    3,
    string_param("Привет"),
    string_param(""),
    ParamValue::String(platform_value("Привет"))
)]
#[case::date(
    4,
    ParamValue::Date(date(2024).into()),
    ParamValue::Date(date(1999).into()),
    ParamValue::Date(date(2024).into())
)]
#[case::blob(
    5,
    ParamValue::Blob(vec![0, 1, 255]),
    ParamValue::Blob(vec![]),
    ParamValue::Blob(vec![0, 1, 255])
)]
fn test_call_typed_function(
    mut typed_add_in: TypedAddIn,
    #[case] method_i: usize,
    #[case] input: ParamValue,
    #[case] out_before: ParamValue,
    #[case] returned: ParamValue,
) {
    let mut params = ParamValues::new(vec![input.clone(), out_before.clone()]);
    assert_eq!(
        typed_add_in.call_as_func(method_i, &mut params),
        Ok(returned)
    );
    assert_eq!(params[0], input);
    assert_eq!(params[1], input);

    let mut params = ParamValues::new(vec![input.clone(), out_before]);
    assert_eq!(typed_add_in.call_as_proc(method_i, &mut params), Ok(()));
    assert_eq!(params[1], input);
}

#[rstest]
#[case::bool(0, ParamValue::Bool(true), ParamValue::Bool(false))]
#[case::int(1, ParamValue::I32(7), ParamValue::I32(0))]
#[case::float(2, ParamValue::F64(-2.25), ParamValue::F64(0.0))]
#[case::str(3, string_param("in"), string_param("out"))]
#[case::date(
    4,
    ParamValue::Date(date(2024).into()),
    ParamValue::Date(date(1999).into())
)]
#[case::blob(5, ParamValue::Blob(vec![1]), ParamValue::Blob(vec![2]))]
fn test_failed_function_leaves_params_alone(
    mut typed_add_in: TypedAddIn,
    #[case] method_i: usize,
    #[case] input: ParamValue,
    #[case] out_before: ParamValue,
) {
    typed_add_in.fail = true;
    let mut params = ParamValues::new(vec![input.clone(), out_before.clone()]);

    assert_eq!(typed_add_in.call_as_func(method_i, &mut params), Err(()));
    assert_eq!(typed_add_in.call_as_proc(method_i, &mut params), Err(()));
    assert_eq!(params[0], input);
    assert_eq!(params[1], out_before);
}

#[rstest]
fn test_function_rejects_other_param_type(
    mut typed_add_in: TypedAddIn,
    #[values(0, 1, 2, 3, 4, 5)] method_i: usize,
) {
    let mut params =
        ParamValues::new(vec![ParamValue::Empty, ParamValue::Empty]);

    assert_eq!(typed_add_in.call_as_func(method_i, &mut params), Err(()));
    assert_eq!(typed_add_in.call_as_proc(method_i, &mut params), Err(()));
}

#[rstest]
#[case(false, Ok(()))]
#[case(true, Err(()))]
fn test_procedure_with_result(
    mut typed_add_in: TypedAddIn,
    #[case] fail: bool,
    #[case] expected: Result<(), ()>,
) {
    typed_add_in.fail = fail;
    let mut params = ParamValues::new(Vec::new());

    assert_eq!(
        typed_add_in.call_as_proc(CHECK_METHOD, &mut params),
        expected
    );
    // there is no return value to call it as a function
    assert_eq!(
        typed_add_in.call_as_func(CHECK_METHOD, &mut params),
        Err(())
    );
}
