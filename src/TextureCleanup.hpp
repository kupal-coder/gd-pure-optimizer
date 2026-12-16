#pragma once

namespace gpo {
// Cocos removes only cache-owned textures; never purge the whole texture cache.
// Template keeps this decision testable without loading the game engine.
template <class TextureCache>
bool cleanupUnusedTextures(TextureCache* cache, bool enabled, bool optedIn) {
    if (!enabled || !optedIn || !cache) return false;
    cache->removeUnusedTextures();
    return true;
}
}
