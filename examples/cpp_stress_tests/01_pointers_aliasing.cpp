#include <iostream>

struct Node {
    int val;
    Node* prev;
    Node* next;
    Node(int v) : val(v), prev(nullptr), next(nullptr) {}
};

void link_and_mutate(Node* a, Node* b) {
    a->next = b;
    b->prev = a;

    // İki farklı pointer aynı bellek adresini değiştiriyor
    int* p1 = &(a->next->val);
    int* p2 = &(b->val);
    *p1 += 10;
    *p2 *= 2;
}

int main() {
    Node* n1 = new Node(5);
    Node* n2 = new Node(10);
    link_and_mutate(n1, n2);
    std::cout << n1->next->val << " " << n2->prev->val << "\n";
    delete n1;
    delete n2;
    return 0;
}
