#pragma once

namespace gpo {
// The caller must keep the referenced level alive for this guard's lifetime.
class DetailOverride {
    bool* m_toggle = nullptr;
public:
    DetailOverride() = default;
    DetailOverride(DetailOverride const&) = delete;
    DetailOverride& operator=(DetailOverride const&) = delete;
    ~DetailOverride() { restore(); }

    void apply(bool* toggle, bool enabled, bool hasCreatorLdm) {
        restore();
        if (toggle && enabled && hasCreatorLdm && !*toggle) {
            m_toggle = toggle;
            *m_toggle = true;
        }
    }

    void restore() {
        if (m_toggle) {
            *m_toggle = false;
            m_toggle = nullptr;
        }
    }
};
}
