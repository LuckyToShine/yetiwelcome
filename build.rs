fn main() {
    // Fixed light style: the brand palette is light-only, like the Yeti Linux website.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-light".into());
    slint_build::compile_with_config("ui/yetiwelcome.slint", config).expect("ui/yetiwelcome.slint");
}
