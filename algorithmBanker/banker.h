#pragma once
#include <vector>

bool isSafeState(const std::vector<int>& available,
                 const std::vector<std::vector<int>>& allocation,
                 const std::vector<std::vector<int>>& max_demand,
                 std::vector<int>& safeSequence);