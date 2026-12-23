use std::io;
use std::sync::Arc;

use snapfit::container;

pub trait Settings {
    fn motto(&self) -> &str;
}

#[derive(Clone)]
pub struct Config;

impl Config {
    pub fn gen() -> Self {
        Self
    }
}

impl Settings for Config {
    fn motto(&self) -> &str {
        "Welcome"
    }
}

pub struct Store;

impl Store {
    pub async fn gen() -> Result<Self, io::Error> {
        Ok(Self)
    }
}

pub struct Report(pub Arc<Config>);

impl Report {
    pub fn builder() -> ReportBuilder {
        ReportBuilder(None)
    }

    pub fn gen() -> ReportBuilder {
        ReportBuilder(None)
    }
}

pub struct ReportBuilder(Option<Arc<Config>>);

impl ReportBuilder {
    pub fn gen(self, config: Arc<Config>) -> Self {
        Self(Some(config))
    }

    pub fn build(self) -> Report {
        Report(self.0.unwrap_or_else(|| Arc::new(Config)))
    }

    pub fn check(self) -> Result<Report, io::Error> {
        Ok(self.build())
    }
}

pub struct Memo(pub Arc<Config>);

impl Memo {
    pub fn gen() -> MemoBuilder {
        MemoBuilder
    }
}

pub struct MemoBuilder;

impl MemoBuilder {
    pub fn gen(self, config: Arc<Config>) -> FilledMemoBuilder {
        FilledMemoBuilder(config)
    }
}

pub struct FilledMemoBuilder(Arc<Config>);

impl FilledMemoBuilder {
    pub fn gen(self) -> Memo {
        Memo(self.0)
    }
}

#[container(field_defaults(leaf_build = constructor(gen)))]
pub struct Reports {
    #[singleton]
    gen: Arc<Config>,

    #[singleton(implementation = Config)]
    settings: Arc<dyn Settings>,

    #[singleton]
    spare: Arc<Config>,

    #[singleton(deps = [gen], build = builder)]
    report: Arc<Report>,

    #[singleton(deps = [gen = spare], build = builder(start = gen))]
    copy: Arc<Report>,

    #[singleton(build = constructor(gen))]
    named: Arc<Config>,

    #[singleton(deps = [gen], build = builder(start = gen, finish = gen))]
    memo: Arc<Memo>,

    #[transient(deps = [gen], build = builder)]
    draft: Report,

    #[transient(deps = [gen], build = builder(finish = check), fallible = true, error = io::Error)]
    checked: Report,
}

macro_rules! archive {
    ($function:ident, $field:ident, [$($dep:tt)*]) => {
        #[container(
            concurrent_build = true,
            field_defaults(leaf_build = constructor($function), async = true, fallible = true)
        )]
        pub struct Archive {
            #[singleton]
            store: Arc<Store>,

            #[singleton(async = false, fallible = false)]
            $field: Arc<Config>,

            #[singleton(deps = [$($dep)*], build = builder, async = false, fallible = false)]
            report: Arc<Report>,
        }
    };
}

archive!(gen, gen, [gen]);
