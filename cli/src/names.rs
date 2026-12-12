use heck::ToUpperCamelCase;

/// Module names the core already uses; a context or aggregate may not take them.
const RESERVED: [&str; 7] = ["shared", "ports", "testing", "outbox", "inbox", "app", "crate"];

/// Every spelling of an aggregate and its context that the templates need.
pub struct Names {
    pub aggregate: String,
    pub pascal: String,
    pub plural: String,
    pub context: String,
    pub context_pascal: String,
    pub table: String,
}

impl Names {
    pub fn new(aggregate: &str, context: &str, table: Option<&str>) -> Result<Self, String> {
        for (label, name) in [("name", aggregate), ("context", context)] {
            if !is_snake_case(name) || RESERVED.contains(&name) {
                return Err(format!(
                    "the {label} `{name}` must be snake case (such as `credit_note`) and not one of {RESERVED:?}"
                ));
            }
        }

        Ok(Self {
            aggregate: aggregate.to_owned(),
            pascal: aggregate.to_upper_camel_case(),
            plural: format!("{aggregate}s"),
            context: context.to_owned(),
            context_pascal: context.to_upper_camel_case(),
            table: table.map_or_else(|| format!("{aggregate}s"), str::to_owned),
        })
    }

    pub fn render(&self, template: &str) -> String {
        template
            .replace("{{Aggregate}}", &self.pascal)
            .replace("{{aggregates}}", &self.plural)
            .replace("{{aggregate}}", &self.aggregate)
            .replace("{{Context}}", &self.context_pascal)
            .replace("{{context}}", &self.context)
            .replace("{{table}}", &self.table)
    }
}

fn is_snake_case(name: &str) -> bool {
    name.starts_with(|character: char| character.is_ascii_lowercase())
        && !name.ends_with('_')
        && !name.contains("__")
        && name
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')
}
