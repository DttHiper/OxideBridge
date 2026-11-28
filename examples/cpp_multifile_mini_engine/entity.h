#ifndef ENTITY_H
#define ENTITY_H

#include <string>

class Scene; // Forward declaration

class Entity {
private:
    int id_;
    std::string name_;
    int hp_;
    Scene* scene_;

public:
    Entity(int id, const std::string& name, int hp);
    ~Entity();

    int id() const;
    int hp() const;
    const std::string& name() const;

    void attach_scene(Scene* s);
    void send_pulse(int power);
    void receive_pulse(int sender_id, int power);
};

#endif