#include "../src/TextureCleanup.hpp"
#include <cassert>

struct FakeCache {
    int calls = 0;
    void removeUnusedTextures() { ++calls; }
};

int main() {
    FakeCache cache;
    assert(!gpo::cleanupUnusedTextures(&cache, false, false));
    assert(!gpo::cleanupUnusedTextures(&cache, false, true));
    assert(!gpo::cleanupUnusedTextures(&cache, true, false));
    assert(!gpo::cleanupUnusedTextures(static_cast<FakeCache*>(nullptr), true, true));
    assert(cache.calls == 0);
    assert(gpo::cleanupUnusedTextures(&cache, true, true));
    assert(cache.calls == 1);
}
