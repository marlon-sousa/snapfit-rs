//! Containers whose types are in parentheses Rust does not need, on fields,
//! inside an `Arc`, and in each setting that takes a type, each of which
//! rustc must report once, however many places snapfit writes the type in,
//! and entries of a dispatched type's lists spelt as an implementation it
//! already holds but for their parentheses, which it does not report.

use std::fmt;
use std::sync::Arc;
use snapfit::{container, static_dispatch};

#[static_dispatch]
pub trait Reader {}

#[derive(Clone, Default)]
pub struct DiskReader;

impl DiskReader {
    pub fn new() -> Self {
        Self
    }
}

impl Reader for DiskReader {}

pub struct TapeReader;

impl Reader for TapeReader {}

macro_rules! disk_reader {
    () => {
        DiskReader
    };
}

pub struct Desk;

impl Desk {
    pub async fn new(_reader: Arc<dyn Reader>) -> Self {
        Self
    }
}

#[derive(Debug)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the library is closed")
    }
}

impl std::error::Error for Closed {}

pub struct Loan {
    pub days: u8,
}

pub struct Visit {
    pub days: u8,
}

pub struct Pass;

impl Pass {
    pub fn open(_visit: Visit) -> Result<Self, Closed> {
        Ok(Self)
    }
}

#[container(concurrent_build = true)]
pub struct Library {
    #[singleton(implementation = (DiskReader))]
    reader: (Arc<dyn Reader>),
    #[singleton(deps = [reader], async = true)]
    desk: Arc<(Desk)>,
    #[transient(context = (&Loan), build = factory)]
    visit: (Visit),
    #[transient(deps = [visit], context = &Loan, fallible = true, error = (Closed), build = constructor(open))]
    pass: Pass,
    #[transient(build = factory)]
    ranking: (impl Copy),
}

impl LibraryFactories for Library {
    fn build_visit(inputs: LibraryVisitInputs<'_>) -> Visit {
        Visit {
            days: inputs.context.days,
        }
    }

    fn build_ranking(_inputs: LibraryRankingInputs) -> impl Copy {
        1_u32
    }
}

#[container]
#[static_dispatch_for(Reader as Readers)]
#[extend_static_dispatch(Readers, [
    (self::DiskReader),
    (self::DiskReader),
    (DiskReader),
])]
pub struct Archive {
    #[singleton(implementation = DiskReader)]
    reader: Arc<Readers>,
    #[singleton(implementation = (DiskReader))]
    spare: Arc<Readers>,
    #[singleton(build = factory, implementations = [(TapeReader), DiskReader])]
    chosen: Arc<Readers>,
    #[singleton(build = factory, implementations = [
        (TapeReader),
        (DiskReader),
    ])]
    other: Arc<Readers>,
}

impl ArchiveFactories for Archive {
    fn build_other(_inputs: ArchiveOtherInputs) -> Arc<Readers> {
        Arc::new(Readers::of(DiskReader))
    }

    fn build_chosen(_inputs: ArchiveChosenInputs) -> Arc<Readers> {
        Arc::new(Readers::of(TapeReader))
    }
}

macro_rules! shelf {
    ($reader:ty) => {
        #[container]
        pub struct Shelf {
            #[singleton(implementation = DiskReader)]
            reader: $reader,
            #[singleton(implementation = DiskReader)]
            spare: $reader,
            #[singleton(implementation = (disk_reader!()))]
            through_a_macro: Arc<dyn Reader>,
        }
    };
}

shelf!((Arc<dyn Reader>));
