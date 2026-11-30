#include <cstdint>

int add_values(int a, int b) {
    return a + b;
}

TEST(MathSuite, AddsPositiveNumbers) {
    EXPECT_EQ(add_values(2, 3), 5);
    ASSERT_NE(add_values(2, 3), 6);
    EXPECT_TRUE(add_values(10, -4) == 6);
}

TEST_CASE("Subtraction check", "[math]") {
    REQUIRE(add_values(5, -5) == 0);
}
