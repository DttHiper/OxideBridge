#ifndef SCENE_H
#define SCENE_H

#include <vector>
#include <string>

class Entity; // Forward declaration

class Scene {
private:
    std::string title_;
    std::vector<Entity*> entities_;

public:
    explicit Scene(const std::string& title);
    ~Scene();

    void add_entity(Entity* e);
    void broadcast_pulse(int sender_id, int power);
    void print_summary() const;
};

#endif