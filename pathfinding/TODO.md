Implement:

Grid-Based \[A^{*}\] (A-Star) with a Binary  Heap Priority Queue: Used to find a
coarse, high-level path  across the map terrain while  avoiding static obstacles
like trees,  mountains, or  buildings.

Flow Fields  (Vector Fields):  Instead of
calculating 200 separate paths, a Flow Field calculates one path matrix toward a
destination. It generates a grid of  direction vectors across the map. All units
moving to that destination  simply look at the vector under  their feet and move
in  that direction.  This is  how games  like Supreme  Commander handle  massive
armies seamlessly. 
