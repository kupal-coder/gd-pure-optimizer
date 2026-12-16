#include "../src/ParticlePolicy.hpp"
#include <cassert>
#include <limits>

int main() {
    // Only empty systems in gameplay are eligible; all other draws pass through.
    static_assert(gpo::skipEmptyParticleDraw(true, true, 0));
    static_assert(!gpo::skipEmptyParticleDraw(true, true, 1));
    static_assert(!gpo::skipEmptyParticleDraw(true, true, 1000));
    static_assert(!gpo::skipEmptyParticleDraw(false, true, 0));
    static_assert(!gpo::skipEmptyParticleDraw(true, false, 0));
    static_assert(!gpo::skipEmptyParticleDraw(false, false, 0));
    assert(gpo::scaledEmission(100.f, 50, true) == 50.f);
    assert(gpo::scaledEmission(100.f, 0, true) == 0.f);
    assert(gpo::scaledEmission(100.f, 100, true) == 100.f);
    assert(gpo::scaledEmission(100.f, -2, true) == 0.f);
    assert(gpo::scaledEmission(100.f, 500, true) == 100.f);
    assert(gpo::scaledEmission(100.f, 50, false) == 100.f);
    assert(gpo::scaledEmission(-1.f, 50, true) == -1.f);
    assert(std::isnan(gpo::scaledEmission(std::numeric_limits<float>::quiet_NaN(), 50, true)));
}
