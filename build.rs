use slint_build::{CompilerConfiguration, DefaultTranslationContext};

fn main() {
    // Fixed light style: the brand palette is light-only, like the Yeti Linux website.
    // Spanish is the source language in the .slint file; lang/en holds the English .po,
    // compiled into the binary so no gettext files are needed at runtime.
    let config = CompilerConfiguration::new()
        .with_style("fluent-light".into())
        .with_bundled_translations("lang")
        .with_default_translation_context(DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/yetiwelcome.slint", config).expect("ui/yetiwelcome.slint");
}
