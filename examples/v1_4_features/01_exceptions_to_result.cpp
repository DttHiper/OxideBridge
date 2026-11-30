#include <iostream>
#include <stdexcept>
#include <string>

struct ParseError : public std::runtime_error {
    ParseError(const std::string& msg) : std::runtime_error(msg) {}
};

int parse_port(int raw) {
    if (raw <= 0) {
        throw std::invalid_argument("port must be positive");
    }
    if (raw > 65535) {
        throw std::runtime_error("port out of range");
    }
    return raw;
}

int validate_service(int raw) {
    int p = parse_port(raw);
    if (p < 1024) {
        throw ParseError("privileged port");
    }
    return p;
}

int main() {
    int inputs[] = {0, 80, 70000, 8080};
    for (int i = 0; i < 4; ++i) {
        try {
            int ok_port = validate_service(inputs[i]);
            std::cout << "OK: " << ok_port << "\n";
        } catch (const std::invalid_argument& e) {
            std::cout << "INVALID: " << e.what() << "\n";
        } catch (const std::runtime_error& e) {
            std::cout << "RUNTIME: " << e.what() << "\n";
        } catch (const std::exception& e) {
            std::cout << "ERR: " << e.what() << "\n";
        }
    }
    return 0;
}
