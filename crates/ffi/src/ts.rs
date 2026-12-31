use std::collections::BTreeMap;

use tonight_core::wire;
use ts_rs::{Config, TypeVisitor, TS};

struct Declarations<'a> {
    cfg: &'a Config,
    out: BTreeMap<String, String>,
}

impl TypeVisitor for Declarations<'_> {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if T::output_path().is_none() {
            return;
        }
        let name = T::ident(self.cfg);
        let decl = T::decl(self.cfg);
        if let Some(known) = self.out.get(&name) {
            assert!(*known == decl, "two wire types are both named {name}");
            return;
        }
        self.out.insert(name, decl);
        T::visit_dependencies(self);
    }
}

pub fn declarations() -> String {
    let cfg = Config::new().with_large_int("number");
    let mut seen = Declarations { cfg: &cfg, out: BTreeMap::new() };
    seen.visit::<wire::Request>();
    seen.visit::<wire::Catalog>();
    seen.visit::<wire::ThemeList>();
    seen.visit::<wire::Vocab>();
    seen.visit::<wire::ShelfView>();
    seen.visit::<wire::GameDetail>();
    seen.visit::<wire::Images>();
    seen.visit::<wire::Saved>();
    seen.visit::<wire::Tonight>();
    seen.visit::<wire::Exported>();
    seen.visit::<wire::Restored>();
    seen.visit::<wire::QrPicture>();
    seen.visit::<wire::Wished>();
    seen.visit::<wire::Tagged>();
    seen.visit::<wire::Stored>();
    seen.visit::<wire::SharePlan>();
    seen.visit::<wire::ShareMerged>();
    seen.visit::<wire::WireError>();
    let mut text = String::new();
    for decl in seen.out.values() {
        text.push_str("export ");
        text.push_str(decl);
        text.push_str("\n\n");
    }
    text.truncate(text.trim_end().len());
    text.push('\n');
    text
}
