#include "scene.h"
#include "entity.h"
#include "common.h"
#include <iostream>

// common.h icinde extern bildirilen globalin tek tanimi
int g_event_count = 0;

// Internal linkage: entity.cpp ile AYNI isimde ama farkli islevde
static int compute_bonus(int val) {
    return val * 2;
}

Scene::Scene(const std::string& title) : title_(title) {}

Scene::~Scene() {
    std::cout << "Sahne kapandi: " << title_ << "\n";
}

void Scene::add_entity(Entity* e) {
    entities_.push_back(e);
    e->attach_scene(this);
}

void Scene::broadcast_pulse(int sender_id, int power) {
    int amplified = compute_bonus(power);
    std::cout << format_tag("SCN", static_cast<int>(entities_.size()))
              << " " << title_ << " yayinliyor: " << amplified << "\n";
    for (Entity* e : entities_) {
        e->receive_pulse(sender_id, amplified);
    }
}

void Scene::print_summary() const {
    std::cout << "=== Ozet (" << title_ << ") | Toplam olay: "
              << g_event_count << " ===\n";
    for (const Entity* e : entities_) {
        std::cout << " - " << e->name() << ": HP=" << e->hp() << "\n";
    }
}