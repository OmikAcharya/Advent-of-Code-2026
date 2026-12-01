#include <iostream>
#include <map>
#include <vector>

using namespace std;

int main(){
    map<int, int> a;
    int f;
    while(cin >> f){
        a[f]++;
    }
    vector<pair<int, int>> woah;
    for(auto i: a)  woah.push_back({i.second, i.first});
    
    // part 1
    // sort(woah.rbegin(), woah.rend());
    
    // part 2
    // sort(woah.begin(), woah.end());
    
    sort(woah.begin(), woah.end());
    
    cout << woah[0].second * woah[1].second * woah[2].second;
    return 0;
}
