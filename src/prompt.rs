// src/prompt.rs
use anyhow::Result;
use std::fs;
use tera::{Tera, Context};

pub fn render_prompt(template_path: &str, stdin_content: &str) -> Result<String> {
    let mut tera = Tera::new("templates/*")?;
    // 但更灵活的方式是直接从文件加载
    let template_str = fs::read_to_string(template_path)?;
    let template_name = "prompt";
    tera.add_raw_template(template_name, &template_str)?;

    let mut context = Context::new();
    context.insert("diff", &stdin_content);

    let rendered = tera.render(template_name, &context)?;
    Ok(rendered)
}