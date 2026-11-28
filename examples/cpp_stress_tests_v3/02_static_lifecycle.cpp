#include <iostream>

struct Logger {
    const char* name;
    Logger(const char* n) : name(n) { std::cout << "+ " << name << "\n"; }
    ~Logger() { std::cout << "- " << name << "\n"; }
};

Logger global_log("Global");

void trigger_local() {
    static Logger local_log("LocalStatic");
    std::cout << "Inside trigger\n";
}

int main() {
    std::cout << "Main basladi\n";
    trigger_local();
    trigger_local(); // Ikinci kez olusturulmamali
    std::cout << "Main bitti\n";
    return 0;
}
