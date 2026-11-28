#include "entity.h"
#include "scene.h"

int g_total_ticks = 0;

static int internal_calc(int x) {
    return x * 2 + 1;
}

Entity::Entity(int id, int hp) : id(id), hp(hp) {}

void Entity::tick() {
    hp = clamp_score(hp + internal_calc(1), 0, 200);
    g_total_ticks++;
}

int Entity::power_in(const Scene* scene) const {
    return scale_points(hp + scene->frame, 2);
}
