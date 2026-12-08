use std::io;

use super::TypedBuildResult;

#[test]
fn a_result_is_handed_back_as_it_is() {
    let failed = Err::<u16, _>(io::Error::from(io::ErrorKind::AddrInUse));

    let kept = failed.into_result().map_err(|error| error.kind());

    assert_eq!(kept, Err(io::ErrorKind::AddrInUse));
    assert_eq!(Ok::<_, io::Error>(8080).into_result().ok(), Some(8080));
}
