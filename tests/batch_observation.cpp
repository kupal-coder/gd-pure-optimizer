#include "../src/BatchObservation.hpp"
#include <cassert>
#include <cstdint>
#include <limits>
int main() {
    gpo::BatchObservation obs;
    auto empty = obs.finish();
    assert(empty.sampled == 0 && empty.dropped == 0 && empty.batches == 0);
    obs.record(0); obs.record(1); obs.record(1);
    auto two = obs.finish();
    assert(two.sampled == 2 && two.dropped == 0 && two.batches == 2);
    obs.reset();
    for (int i = 0; i < 300; ++i) obs.record(std::numeric_limits<std::uint32_t>::max());
    auto capped = obs.finish();
    assert(capped.sampled == 256 && capped.dropped == 44 && capped.batches == 256);
    obs.reset();
    assert(obs.finish().sampled == 0);
}
