use native_api_1c_macro::extern_functions;

extern_functions! {
    #[add_in_component(unknown = "value")]
    MyAddIn::new(),
}

fn main() {}
