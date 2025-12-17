

pub  struct  Node<T> {
    pub value : T,
    pub next : Option<Box<Node<T>>>,
}

pub  struct  LinkedList<T> {
    pub head : Option<Box<Node<T>>>,
    length :  usize , 
}

impl<T> Node<T> {
    pub fn new(value: T) -> Self {

        Node { 
            value,
            next: None }
    }
}


impl<T>  LinkedList<T> {

    //new  linked list
    pub fn  new() -> Self {
        LinkedList {
            head: None  , 
            length: 0  ,
        }
    }

    // add  value  to  the  front  of  the  list
    pub fn  push_front(&mut  self  , value  : T ) {
        
        let mut  new_node  =  Box::new(Node::new(value)) ;

        // take  the  old  head
        let old_head  =  self.head.take() ;
        new_node.next  =  old_head ;

        // set  the  new  head
        self.head  =  Some(new_node) ;
        self.length += 1 ;
    }

    pub fn push_back(&mut  self , value : T ) {

        let  new_node  =  Box::new(Node::new(value)) ;

        if  self.head.is_none() {
            self.head = Some(new_node);
        }else  {
            let mut  current  =  &mut  self.head;

            while  let Some(  node  ) =  current  {

                if node.next.is_none() {
                    node.next = Some(new_node);
                    break;
                } 

                current = &mut node.next;
            }
        }
        self.length += 1 ;
    }


    pub  fn pop_front(&mut self ) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.length -= 1 ;
            node.value
        })
    }

    pub fn  is_empty(&self) -> bool {
        self.head.is_none()
    }


    pub fn len(&self) -> usize {
        self.length
    }

    pub  fn display(&self) where T: std::fmt::Display {
        let mut  current  = &self.head;

        print!("Liste : ");

        while let Some( node) = current {
            print!("{} -> ", node.value);
            current = &node.next;
        }

        println!("None");
    }

    pub  fn contains(&self , target: &T) -> bool where T: PartialEq {
        let mut current = &self.head;

        while let Some( node) = current {
            if &node.value == target {
                return true;
            }
            current = &node.next;
        }

        false
    }

}


fn main() {
    let mut  list = LinkedList::new();

    println!("Liste vide ? : {}", list.is_empty());

    list.push_front(10);
    list.push_front(20);
    list.push_back(5);
    list.push_front(24);
    list.push_back(40);

    list.display();

    println!("Taille de la liste : {}", list.len());
    println!("Contient 20 ? : {}", list.contains(&20));
    println!("Contient 99 ? : {}", list.contains(&99));

    let removed = list.pop_front();

    println!("Element supprimé : {:?}", removed);

    list.display();

    println!("Parcours des elements : ");

    let mut  current  =  &list.head;
    let mut  index = 0 ;

    while let Some(node) = current {
        println!("Element {} : {}", index, node.value);
        current = &node.next;
        index += 1 ;
    }
}
