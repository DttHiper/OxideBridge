#include "scene.h"
#include "entity.h"

int main() {
    Scene arena("Arena-1");
    Entity hero(1, "Hero", 100);
    Entity bot(2, "Bot", 80);
    Entity boss(3, "Boss", 200);

    arena.add_entity(&hero);
    arena.add_entity(&bot);
    arena.add_entity(&boss);

    hero.send_pulse(10);
    bot.send_pulse(5);

    arena.print_summary();
    return 0;
}