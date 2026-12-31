use tracing_subscriber::{Layer, Registry};

/// Layers registered by the application.
#[derive(Default)]
pub struct LogLayers {
    #[cfg(feature = "opentelemetry")]
    ignore_incoming_traces: bool,
    pub(crate) layers: Vec<Box<dyn Layer<Registry> + Send + Sync>>,
}

impl LogLayers {
    /// Sets whether incoming HTTP requests continue the trace named in their W3C `traceparent`
    /// and `tracestate` headers.
    ///
    /// Defaults to `true`, so requests from other instrumented services join the caller's trace.
    /// Pass `false` on applications exposed directly to untrusted clients so callers cannot
    /// choose trace IDs, influence `parentbased_*` sampling decisions, or inject `tracestate`
    /// values that propagate to outgoing requests.
    ///
    /// ```no_run
    /// laravel::Application::configure().with_logging(|logging, _| {
    ///     logging.continue_incoming_traces(false);
    /// });
    /// ```
    #[cfg(feature = "opentelemetry")]
    pub fn continue_incoming_traces(&mut self, enabled: bool) -> &mut Self {
        self.ignore_incoming_traces = !enabled;
        self
    }

    #[cfg(feature = "opentelemetry")]
    pub(super) fn continues_incoming_traces(&self) -> bool {
        !self.ignore_incoming_traces
    }

    /// Register a tracing layer.
    pub fn layer<L>(&mut self, layer: L) -> &mut Self
    where
        L: Layer<Registry> + Send + Sync + 'static,
    {
        self.layers.push(Box::new(layer));
        self
    }
}

impl std::fmt::Debug for LogLayers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LogLayers")
            .field("layers", &self.layers.len())
            .finish_non_exhaustive()
    }
}
