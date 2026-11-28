#ifndef ENTITY_H
#define ENTITY_H

#include "common.h"

class Scene;

class Entity {
public:
    int id;
    int hp;

    Entity(int id, int hp);
    void tick();
    int power_in(const Scene* scene) const;
};

#include "scene.h"

#endif
