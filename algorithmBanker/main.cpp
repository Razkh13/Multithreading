#include <iostream>
#include <string>
#include "banker.h"

void checkAndPrint(const std::string& caseName,
                   const std::vector<int>& available,
                   const std::vector<std::vector<int>>& allocation,
                   const std::vector<std::vector<int>>& max_demand) {
    
    std::vector<int> safeSequence;
    std::cout << caseName << " ";
    
    if (isSafeState(available, allocation, max_demand, safeSequence)) {
        std::cout << "Система находится в БЕЗОПАСНОМ состоянии.\n";
        std::cout << "Безопасная последовательность: P";
        for (size_t i = 0; i < safeSequence.size(); ++i) {
            std::cout << safeSequence[i];
            if (i != safeSequence.size() - 1) std::cout << " -> P";
        }
        std::cout << "\n";
    } else {
        std::cout << "Система находится в НЕБЕЗОПАСНОМ состоянии. Возможен deadlock.\n";
    }
    std::cout << "\n";
}

int main() {
    std::vector<int> available1 = {3, 3, 2};
    std::vector<std::vector<int>> allocation1 = {
        {0, 1, 0}, 
        {2, 0, 0}, 
        {3, 0, 2}, 
        {2, 1, 1}, 
        {0, 0, 2}  
    };
    std::vector<std::vector<int>> max1 = {
        {7, 5, 3}, 
        {3, 2, 2}, 
        {9, 0, 2}, 
        {2, 2, 2}, 
        {4, 3, 3}  
    };
    checkAndPrint("случай 1: Безопасный пример", available1, allocation1, max1);

    std::vector<int> available2 = {1, 1, 1}; 
    std::vector<std::vector<int>> allocation2 = {
        {1, 1, 1}, 
        {2, 0, 0}, 
        {3, 0, 2}, 
        {2, 1, 1}, 
        {0, 0, 2}  
    };
    checkAndPrint("случай 2: Небезопасный пример", available2, allocation2, max1);

    return 0;
}