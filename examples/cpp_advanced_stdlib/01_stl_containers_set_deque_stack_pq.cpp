#include <iostream>
#include <set>
#include <deque>
#include <stack>
#include <queue>

int main() {
    std::set<int> s = {30, 10, 20, 10};
    s.insert(25);
    s.erase(10);
    std::cout << "set len=" << s.size() << " has20=" << s.count(20) << " has10=" << s.count(10) << "\n";

    std::deque<int> dq;
    dq.push_back(2);
    dq.push_front(1);
    dq.push_back(3);
    std::cout << "dq front=" << dq.front() << " back=" << dq.back() << "\n";
    dq.pop_front();
    std::cout << "dq after pop=" << dq.front() << "\n";

    std::stack<int> st;
    st.push(100);
    st.push(200);
    std::cout << "stack top=" << st.top() << "\n";
    st.pop();
    std::cout << "stack after=" << st.top() << "\n";

    std::priority_queue<int> pq;
    pq.push(5);
    pq.push(50);
    pq.push(15);
    std::cout << "pq top=" << pq.top() << "\n";
    pq.pop();
    std::cout << "pq next=" << pq.top() << "\n";
    return 0;
}
