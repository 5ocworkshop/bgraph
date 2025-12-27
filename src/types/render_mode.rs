// <FILE>src/types/RenderMode.rs</FILE> - <DESC>Graph rendering mode enum</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph OFPF refactor: Type extraction</WCTX>
// <CLOG>Extracted RenderMode enum to separate file following OFPF</CLOG>

/// Rendering mode for the graph
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderMode {
    /// Use Braille characters for high-resolution filled area graphs (default)
    Braille,
    /// Use simple block characters for fallback compatibility
    Block,
}

// <FILE>src/types/RenderMode.rs</FILE> - <DESC>Graph rendering mode enum</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>
