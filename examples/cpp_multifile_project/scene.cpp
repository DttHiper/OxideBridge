#include "scene.h"
#include "common.h"

int g_bonus = 5;

static int internal_calc(int x) {
    return x * 10;
}

Scene::Scene(int frame) : frame(frame) {}

void Scene::add_entity(Entity e) {
    entities.push_back(e);
}

void Scene::step_all() {
    frame++;
    for (int i = 0; i < static_cast<int>(entities.size()); i++) {
        entities[i].tick();
    }
}

int Scene::total_power() const {
    int sum = 0;
    for (int i = 0; i < static_cast<int>(entities.size()); i++) {
        sum += entities[i].power_in(this);
    }
    return sum + internal_calc(1);
}
