#include <iostream>
#include "common.h"
#include "scene.h"
#include "entity.h"

static int internal_calc(int x) {
    return x + 100;
}

int main() {
    Scene sc(1);
    sc.add_entity(Entity(1, 50));
    sc.add_entity(Entity(2, 80));

    sc.step_all();
    sc.step_all();

    int total = sc.total_power();
    std::cout << "frame=" << sc.frame
              << " ticks=" << g_total_ticks
              << " total=" << total
              << " local=" << internal_calc(3) << "\n";
    return 0;
}
