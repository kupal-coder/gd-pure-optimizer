#include "../src/QuadObservation.hpp"
#include <cassert>
#include <cmath>
#include <limits>
struct Point { float x,y,z; };
struct Vertex { Point vertices; };
struct Quad { Vertex bl,br,tl,tr; };
int main() {
    gpo::QuadObservation obs;
    Quad q{{{2,3,0}},{{-1,2,0}},{{1,-4,0}},{{5,8,0}}};
    obs.record(q);
    assert(obs.size() == 1 && obs.invalidCount() == 0);
    auto b = obs.at(0);
    assert(b.minX == -1 && b.minY == -4 && b.maxX == 5 && b.maxY == 8);
    q.tr.vertices.z = std::numeric_limits<float>::infinity();
    obs.record(q);
    assert(obs.size() == 2 && obs.invalidCount() == 1 && std::isnan(obs.at(1).minX));
    for (int i=0; i<300; ++i) obs.record(q);
    assert(obs.size() == 256 && obs.droppedCount() == 46);
    obs.reset();
    assert(obs.size() == 0 && obs.invalidCount() == 0 && obs.droppedCount() == 0);
    Quad many[300]{};
    obs.recordMany(many, 300);
    assert(obs.size() == 256 && obs.droppedCount() == 44);
    obs.recordMany(static_cast<Quad const*>(nullptr), 99);
    assert(obs.droppedCount() == 44);
}
