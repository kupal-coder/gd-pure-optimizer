#include "../src/GlowPolicy.hpp"
#include <cassert>
struct Batch { int id; };
struct Layer {
    Batch *m_glowLayerT4, *m_glowLayerT3, *m_glowLayerT2, *m_glowLayerT1;
    Batch *m_glowLayerB1, *m_glowLayerB2, *m_glowLayerB3, *m_glowLayerB4, *m_glowLayerB5;
};
int main() {
    Batch b[10]{};
    Layer layer{&b[0],&b[1],&b[2],&b[3],&b[4],&b[5],&b[6],&b[7],&b[8]};
    for (int i = 0; i < 9; ++i) {
        assert(gpo::skipGlowBatch(true, true, &layer, &b[i]));
        assert(!gpo::skipGlowBatch(false, true, &layer, &b[i]));
        assert(!gpo::skipGlowBatch(true, false, &layer, &b[i]));
    }
    assert(!gpo::skipGlowBatch(true, true, &layer, &b[9]));
    assert(!gpo::skipGlowBatch(true, true, static_cast<Layer*>(nullptr), &b[0]));
    assert(!gpo::skipGlowBatch(true, true, &layer, static_cast<Batch*>(nullptr)));
    layer.m_glowLayerT4 = nullptr;
    assert(!gpo::skipGlowBatch(true, true, &layer, &b[0]));
}
