#ifndef SCENE_H
#define SCENE_H

#include <vector>
#include "common.h"
#include "entity.h"

class Entity;

class Scene {
public:
    int frame;
    std::vector<Entity> entities;

    Scene(int frame);
    void add_entity(Entity e);
    void step_all();
    int total_power() const;
};

#endif
