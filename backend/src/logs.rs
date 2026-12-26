use tracing_subscriber::fmt::format::FmtSpan;

pub fn init_tracing() {
    tracing_subscriber::fmt()
        .compact()
        .with_target(false)
        .with_span_events(FmtSpan::NONE)
        .init();
}
