#include "../src/DetailOverride.hpp"
#include <cassert>

int main() {
    bool toggle = false;
    {
        gpo::DetailOverride guard;
        guard.apply(nullptr, true, true);
        guard.apply(&toggle, false, true);
        assert(!toggle);
        guard.apply(&toggle, true, false);
        assert(!toggle);
        guard.apply(&toggle, true, true);
        assert(toggle);
        guard.restore();
        assert(!toggle);
        guard.restore();
        assert(!toggle);
        guard.apply(&toggle, true, true);
        assert(toggle);
    }
    assert(!toggle); // also restored on failed init or abnormal teardown
    toggle = true;
    {
        gpo::DetailOverride guard;
        guard.apply(&toggle, true, true);
    }
    assert(toggle); // a user's existing LDM preference is never changed
}
