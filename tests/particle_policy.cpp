#include "../src/ParticlePolicy.hpp"
#include <cassert>
#include <cmath>
#include <limits>

struct MockParticle {
    float rate = 100.f;
    int reads = 0;
    int writes = 0;
    float getEmissionRate() { ++reads; return rate; }
    void setEmissionRate(float value) { ++writes; rate = value; }
};

int main() {
    assert(gpo::particlePercent(std::numeric_limits<std::int64_t>::min()) == 0);
    assert(gpo::particlePercent(std::numeric_limits<std::int64_t>::max()) == 100);
    assert(gpo::particlePercent(50) == 50);
    assert(gpo::particleBudget(15) == 0 && gpo::particleBudget(16) == 16);
    assert(gpo::particleBudget(4096) == 4096 && gpo::particleBudget(4097) == 0);
    assert(gpo::particleBudget(std::numeric_limits<std::int64_t>::max()) == 0);
    MockParticle particle;
    gpo::applyEmission(&particle, 50, false);
    assert(particle.reads == 0 && particle.writes == 0 && particle.rate == 100.f);
    gpo::applyEmission(static_cast<MockParticle*>(nullptr), 50, true);
    gpo::applyEmission(&particle, 50, true);
    assert(particle.reads == 1 && particle.writes == 1 && particle.rate == 50.f);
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
