#include "banker.h"

bool isSafeState(const std::vector<int>& available,
                 const std::vector<std::vector<int>>& allocation,
                 const std::vector<std::vector<int>>& max_demand,
                 std::vector<int>& safeSequence) {
    
    int numProcesses = allocation.size();
    int numResources = available.size();

    std::vector<std::vector<int>> need(numProcesses, std::vector<int>(numResources));
    for (int i = 0; i < numProcesses; ++i) {
        for (int j = 0; j < numResources; ++j) {
            need[i][j] = max_demand[i][j] - allocation[i][j];
        }
    }

    std::vector<int> work = available;
    std::vector<bool> finish(numProcesses, false);
    safeSequence.clear();

    int count = 0;
    while (count < numProcesses) {
        bool found = false;
        
        for (int i = 0; i < numProcesses; ++i) {
            if (!finish[i]) {
                bool canFinish = true;
                for (int j = 0; j < numResources; ++j) {
                    if (need[i][j] > work[j]) {
                        canFinish = false;
                        break;
                    }
                }

                if (canFinish) {
                    for (int j = 0; j < numResources; ++j) {
                        work[j] += allocation[i][j];
                    }
                    safeSequence.push_back(i);
                    finish[i] = true;
                    found = true;
                    count++;
                }
            }
        }
        
        if (!found) {
            return false;
        }
    }
    return true;
}