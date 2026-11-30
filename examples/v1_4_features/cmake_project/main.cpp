#include <iostream>
#include "app_config.h"

int main() {
#if defined(ENABLE_BANNER) && ENABLE_BANNER == 1
    std::cout << APP_TAG << ": " << scale_value(7) << "\n";
#else
    std::cout << "disabled\n";
#endif
    return 0;
}
