#include <iostream>
#include <thread>
#include <mutex>
#include <condition_variable>
#include <queue>

int main() {
    std::queue<int> q;
    std::mutex mtx;
    std::condition_variable cv;
    bool done = false;
    int sum = 0;

    std::thread producer([&]() {
        for (int i = 1; i <= 5; ++i) {
            {
                std::lock_guard<std::mutex> lock(mtx);
                q.push(i * 10);
            }
            cv.notify_one();
        }
        {
            std::lock_guard<std::mutex> lock(mtx);
            done = true;
        }
        cv.notify_one();
    });

    std::thread consumer([&]() {
        while (true) {
            std::unique_lock<std::mutex> lock(mtx);
            cv.wait(lock, [&]() { return !q.empty() || done; });
            while (!q.empty()) {
                sum += q.front();
                q.pop();
            }
            if (done) break;
        }
    });

    producer.join();
    consumer.join();
    std::cout << "Toplam: " << sum << "\n";
    return 0;
}
