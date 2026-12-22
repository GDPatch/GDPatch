use gdpatch_editor::bindings::{CodegenBinder, GodotBinder, GodotClass};
use gdpatch_editor::register_classes;
use gdpatch_godot::gdscript::Span;
use gdpatch_godot::gdscript::tokenizer::reconstruct_script_text;
use gobbind::gobbind;

struct Walkable {}

impl GodotClass for Walkable {
    const NAME: &str = "Walkable";

    fn new() -> Self {
        Walkable {}
    }
}

#[gobbind]
impl Walkable {
    fn walkable(arg: String) -> String {
    format!("Hello, {arg}!")
}
}

fn main() {
    let mut binder = CodegenBinder::new("GDPatchFFI".to_owned());
    register_classes(&mut binder);

    let tokens = binder.finish();
    let spanned_tokens = tokens
        .into_iter()
        .map(|token| (token, Span::SYNTHETIC))
        .collect::<Vec<_>>();

    let text = reconstruct_script_text(&spanned_tokens);
    println!("{text}");
}
