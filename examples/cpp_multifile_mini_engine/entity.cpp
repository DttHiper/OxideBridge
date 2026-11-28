#include "entity.h"
#include "scene.h"
#include "common.h"
#include <iostream>

// Internal linkage: scene.cpp icindeki ayni isimli fonksiyonla cakismamali
static int compute_bonus(int val) {
    return val + 5;
}

Entity::Entity(int id, const std::string& name, int hp)
    : id_(id), name_(name), hp_(hp), scene_(nullptr) {}

Entity::~Entity() {
    std::cout << "Drop " << format_tag("ENT", id_) << " " << name_ << "\n";
}

int Entity::id() const { return id_; }
int Entity::hp() const { return hp_; }
const std::string& Entity::name() const { return name_; }

void Entity::attach_scene(Scene* s) {
    scene_ = s;
}

void Entity::send_pulse(int power) {
    if (!scene_) return;
    int boosted = compute_bonus(power);
    std::cout << format_tag("ENT", id_) << " " << name_
              << " sinyal gonderdi: " << boosted << "\n";
    scene_->broadcast_pulse(id_, boosted);
}

void Entity::receive_pulse(int sender_id, int power) {
    if (sender_id == id_) return;
    g_event_count++;
    hp_ -= power;
    std::cout << format_tag("ENT", id_) << " " << name_
              << " hasar aldi (-" << power << "), HP=" << hp_ << "\n";
}