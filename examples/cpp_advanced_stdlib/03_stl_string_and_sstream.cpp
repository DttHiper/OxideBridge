#include <iostream>
#include <string>
#include <sstream>

int main() {
    std::string s = "OxideBridge-2026";
    std::string sub = s.substr(5, 6);
    size_t pos = s.find("2026");
    s.append("!");

    std::ostringstream oss;
    oss << sub << ":" << pos << ":" << s;
    std::string built = oss.str();

    int num = std::stoi("42");
    double fp = std::stod("3.5");
    std::cout << built << " | calc=" << (num + fp) << "\n";
    return 0;
}
