#include "../src/ParticleRenderPolicy.hpp"
#include <cassert>
#include <initializer_list>
struct Batch {};
struct Layer {
    Batch *m_particleBlendingLayerT5, *m_particleBlendingLayerB0;
    Batch *m_particleLayerT4, *m_particleBlendingLayerT4, *m_particleLayerT3, *m_particleBlendingLayerT3;
    Batch *m_particleLayerT2, *m_particleBlendingLayerT2, *m_particleLayerT1, *m_particleBlendingLayerT1;
    Batch *m_particleLayerB1, *m_particleBlendingLayerB1, *m_particleLayerB2, *m_particleBlendingLayerB2;
    Batch *m_particleLayerB3, *m_particleBlendingLayerB3, *m_particleLayerB4, *m_particleBlendingLayerB4;
    Batch *m_particleLayerB5, *m_particleBlendingLayerB5;
};
int main() {
    Batch b[21]{};
    Layer l{&b[0],&b[1],&b[2],&b[3],&b[4],&b[5],&b[6],&b[7],&b[8],&b[9],
            &b[10],&b[11],&b[12],&b[13],&b[14],&b[15],&b[16],&b[17],&b[18],&b[19]};
    for (int i=0; i<20; ++i) {
        assert(gpo::skipParticleBatch(true, true, &l, &b[i]));
        assert(!gpo::skipParticleBatch(false, true, &l, &b[i]));
        assert(!gpo::skipParticleBatch(true, false, &l, &b[i]));
    }
    assert(!gpo::skipParticleBatch(true, true, &l, &b[20]));
    assert(!gpo::skipParticleBatch(true, true, static_cast<Layer*>(nullptr), &b[0]));
    assert(!gpo::skipParticleBatch(true, true, &l, static_cast<Batch*>(nullptr)));
    for (int enabled=0; enabled<2; ++enabled)
        for (int game=0; game<2; ++game)
            for (int batched=0; batched<2; ++batched)
                for (int hide=0; hide<2; ++hide)
                    for (unsigned count : {0u, 1u, 500u})
                        assert(gpo::skipParticleQuad(enabled,game,batched,hide,count) ==
                            (enabled && game && !batched && (hide || count == 0)));
}
