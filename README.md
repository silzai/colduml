> [!WARNING]
> **DISCLAIMER**
> Even though the project description claims to make better diagrams than plantuml, I have not reached anywhere near that level, but the goal is to do that using column-based layouts [1].

> [!WARNING]
> Project is incomplete, I have been busy with some other stuff, I'll get back to it when free.

# Description
This project was inspired by plantuml not giving pleasing layouts to too many nodes in a deployment diagram, so I used a little help from claude, and some papers to attempt to make better diagrams, but this still needs much work. 

The current solutions (plantuml -> dot/mermaid.js -> dagre.js) use the sugiyama method to draw graphs, but there are some better alternatives over the years, which result in fewer crossings and visually pleasing layouts, so I attempt to implement Column-Based Graph Layouts [1] using rust here.

# Credits
The papers used are the following:

[1] Betz, G. et al. 2014. Column-Based Graph Layouts. Journal of Graph Algorithms and Applications. 18, 5 (Dec. 2014), 677–708. DOI:https://doi.org/10.7155/jgaa.00341.

[2] Markus Chimani, Carsten Gutwenger, Petra Mutzel, and Hoi-Ming Wong. 2010. Layer-free upward crossing minimization. ACM J. Exp. Algorithmics 15, Article 2.2 (2010), 27 pages. https://doi.org/10.1145/1671970.1671975

# Methodology & Constraints
I choose the open-source plantuml language to implement my solution, but only the deployment diagram subset is in the `plantuml.pest` right now. `plantuml.pest` contains the `pest` rules for plantuml deployment diagram language.

The execution process in main.rs first takes a plantuml file and converts it into a graph, then the graph is sent to `layout/compute_column_layout` to layout the graph i.e., determine the x and y positions of the nodes, and edges. Then `render_svg` is called to output a svg drawing of the layout.

# TODO
- [ ] Ensure the layout algorithms are true to the papers (Clean up the AI Slop)
- [ ] Custom positioning of nodes using plantuml code
- [ ] Add appropriate image/svg for each element (as opposed to a rectangle that is used for testing at the moment)
- [ ] Fix warnings

Contributions are welcome.
