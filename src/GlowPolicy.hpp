#pragma once

namespace gpo {
// Only identify the specific glow batch-node pointers in the active PlayLayer.
// Never retain the layer or batch pointers: GD owns their lifetimes. Null input,
// disabled settings, and any unknown batch must always use the original draw.
// Suppressing a known batch removes every item in it, including modded content.
template <class Layer, class Batch>
inline bool skipGlowBatch(bool enabled, bool hideGlow, Layer const* layer, Batch const* batch) {
    if (!enabled || !hideGlow || !layer || !batch) return false;
    return batch == layer->m_glowLayerT4 || batch == layer->m_glowLayerT3 ||
        batch == layer->m_glowLayerT2 || batch == layer->m_glowLayerT1 ||
        batch == layer->m_glowLayerB1 || batch == layer->m_glowLayerB2 ||
        batch == layer->m_glowLayerB3 || batch == layer->m_glowLayerB4 ||
        batch == layer->m_glowLayerB5;
}
}
