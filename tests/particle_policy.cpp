#include "../src/ParticlePolicy.hpp"
#include <cassert>
#include <cmath>
#include <limits>

int main() {
    // Only empty systems in gameplay are eligible; all other draws pass through.
    assert(gpo::skipEmptyParticleDraw(true, true, 0));
    assert(!gpo::skipEmptyParticleDraw(true, true, 1));
    assert(!gpo::skipEmptyParticleDraw(true, true, 1000));
    assert(!gpo::skipEmptyParticleDraw(false, true, 0));
    assert(!gpo::skipEmptyParticleDraw(true, false, 0));
    assert(!gpo::skipEmptyParticleDraw(false, false, 0));
    // Cap only newly requested positive capacities and never override a minimum.
    assert(gpo::boundedParticleCapacity(500, 0, 128, true) == 128);
    assert(gpo::boundedParticleCapacity(64, 0, 128, true) == 64);
    assert(gpo::boundedParticleCapacity(500, 256, 128, true) == 256);
    assert(gpo::boundedParticleCapacity(64, 256, 128, true) == 64);
    assert(gpo::boundedParticleCapacity(500, -1, 128, true) == 128);
    assert(gpo::boundedParticleCapacity(0, 0, 128, true) == 0);
    assert(gpo::boundedParticleCapacity(-1, 0, 128, true) == -1);
    assert(gpo::boundedParticleCapacity(500, 0, 0, true) == 500);
    assert(gpo::boundedParticleCapacity(500, 0, -1, true) == 500);
    assert(gpo::boundedParticleCapacity(500, 0, 128, false) == 500);
    assert(gpo::scaledEmission(100.f, 50, true) == 50.f);
    assert(gpo::scaledEmission(100.f, 0, true) == 0.f);
    assert(gpo::scaledEmission(100.f, 100, true) == 100.f);
    assert(gpo::scaledEmission(100.f, -2, true) == 0.f);
    assert(gpo::scaledEmission(100.f, 500, true) == 100.f);
    assert(gpo::scaledEmission(100.f, std::numeric_limits<std::int64_t>::max(), true) == 100.f);
    assert(gpo::scaledEmission(100.f, std::numeric_limits<std::int64_t>::min(), true) == 0.f);
    assert(gpo::scaledEmission(100.f, INT64_C(4294967296), true) == 100.f);
    assert(gpo::scaledEmission(100.f, 50, false) == 100.f);
    assert(gpo::scaledEmission(-1.f, 50, true) == -1.f);
    assert(std::isnan(gpo::scaledEmission(std::numeric_limits<float>::quiet_NaN(), 50, true)));
}
