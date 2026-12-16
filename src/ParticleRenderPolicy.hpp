#pragma once
#include <cstdint>

namespace gpo {
// Only the currently active gameplay layer's named particle batches may be
// skipped. Every other batch and every null input must take the stock path.
// These are rendering-layer labels, not proof that content is nonessential.
template <class Layer, class Batch>
inline bool skipParticleBatch(bool enabled, bool hide, Layer const* l, Batch const* b) {
    if (!enabled || !hide || !l || !b) return false;
    return b == l->m_particleBlendingLayerT5 || b == l->m_particleBlendingLayerB0 ||
        b == l->m_particleLayerT4 || b == l->m_particleBlendingLayerT4 ||
        b == l->m_particleLayerT3 || b == l->m_particleBlendingLayerT3 ||
        b == l->m_particleLayerT2 || b == l->m_particleBlendingLayerT2 ||
        b == l->m_particleLayerT1 || b == l->m_particleBlendingLayerT1 ||
        b == l->m_particleLayerB1 || b == l->m_particleBlendingLayerB1 ||
        b == l->m_particleLayerB2 || b == l->m_particleBlendingLayerB2 ||
        b == l->m_particleLayerB3 || b == l->m_particleBlendingLayerB3 ||
        b == l->m_particleLayerB4 || b == l->m_particleBlendingLayerB4 ||
        b == l->m_particleLayerB5 || b == l->m_particleBlendingLayerB5;
}

// Never bypass an individual system owned by a particle batch node. That node
// submits it separately; intercepting its child would not hide the batch.
inline bool skipParticleQuad(bool enabled, bool gameplay, bool batched, bool hide, std::uint32_t count) {
    return enabled && gameplay && !batched && (hide || count == 0);
}
}
