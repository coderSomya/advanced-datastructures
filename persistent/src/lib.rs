use pointer_machine::Node;

enum ChangeType{
    F1(i32,i32),
    F2(i32,i32),
    F3(&Node, &Node),
}

struct Change{
    change_type: ChangeType,
    time: u64,
}

const P: u64 = 100;

struct NodeData{
    node: Node,
    back_pointers: Vec<&Node>, //at max p
    mods: Vec<Change>, //at max 2p
}

/*
-------------------------------------
|_f1_| back_pointers |              |
|_f2_|               |  MODS        |
|_f3_|               |              |
-------------------------------------

*/

pub NODES: Vec<NodeData> = vec![];

fn get_node_at_version(node_index: u64, version: u64) -> Node{
    let mut node = NODES[node_index].node;

    for mod in NODES[node_index].mods{
        if mod.time <= version{
            match mod.change_type{
                ChangeType::F1(from, to) => {
                    node.node.set_f1(to);
                }
                ChangeType::F2(from, to) => {
                    node.node.set_f2(to);
                }
                ChangeType::F3(from, to) => {
                    node.node.set_f3(to);
                }
            }
        }
    }

    return node;
}


fn modify(node_index: u64, change: Change){
    if NODES[node_index].mods.len() < 2 * P{
        NODES[node_index].mods.push(change);
    }
    else{
        // make a new node and update the old one with adding all the mods to the new node
        let new_node = Node::new(NODES[node_index].node.f1(), NODES[node_index].node.f2(), &NODES[node_index].node.f3());
        for mod in NODES[node_index].mods{
            match mod.change_type{
                ChangeType::F1(from, to) => {
                    new_node.set_f1(to);
                }
                ChangeType::F2(from, to) => {
                    new_node.set_f2(to);
                }
                ChangeType::F3(from, to) => {
                    new_node.set_f3(to);
                }
            }
        }
        NODES[node_index] = NodeData{node: new_node, back_pointers: vec![], mods: vec![]};
        NODES[node_index].mods.push(change);
    }
}