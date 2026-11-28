#ifndef COMMON_H
#define COMMON_H

#include <string>

// Birden fazla .cpp dosyasinda paylasilan extern global
extern int g_event_count;

// Header-only inline fonksiyon (ODR testi)
inline std::string format_tag(const std::string& prefix, int id) {
    return "[" + prefix + "#" + std::to_string(id) + "]";
}

#endif