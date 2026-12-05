import java.util.*;
import java.io.File;

class day_05{
    
    static int applyOperation(String op, int num){
        op = op.substring(1, op.length() - 1);
        if(op.equals("bksp")){    
            return num/10;
        }
        
        if(op.equals("oct")){
            String octal = Integer.toOctalString(num);
            return Integer.parseInt(octal);        
        }
        
        if(op.charAt(0) == '*'){
            int val = Integer.parseInt(op.substring(1));
            return num * val;
        }
        
        if(op.charAt(0) == '/'){
            int val = Integer.parseInt(op.substring(1));
            return num / val;
        }
        
        int ind = op.indexOf('-');
        if(ind == -1){
            int val = Integer.parseInt(op);
            return num*10 + val;
        }
        
        char c1 = op.charAt(0), c2 = op.charAt(op.length() - 1);
        String tmp = ""  + num;
        tmp = tmp.replace(c1, c2);
        num = Integer.parseInt(tmp);
        
        return num;
    }
    
    static int calculate(String a, String b, String c){
        int num = 0;
        num = applyOperation(a, num);
        num = applyOperation(b, num);
        num = applyOperation(c, num);
        return num;
    }
    
    static int calculate(String op, int val){
        val = applyOperation(op, val);
        return val;
    }
    
    static void solve_part_1(String[] operations, Set<Integer>  numbers){
        int n = operations.length;
        for(int i=0; i<n; i++){
            for(int j=0; j<n; j++){
                for(int k=0; k<n; k++){
                    int tmp = calculate(operations[i], operations[j], operations[k]);
                    numbers.add(tmp);
                }
            }
        }
        return;
    }
    
    static void dfs(int currVal, boolean[] vis, String[] operations, Set<Integer>  numbers){
        if(currVal > 9999 || vis[currVal])  return;
        numbers.add(currVal);
        vis[currVal] = true;
        
        for(int i=0; i<operations.length; i++){
            String op = operations[i];
            int newVal = calculate(op, currVal);
            if(newVal != currVal)
                dfs(newVal, vis, operations, numbers);
        }
        
        return;
    }
    
    static void solve_part_2(String[] operations, Set<Integer>  numbers){
        
        boolean[] vis = new boolean[10000];
        dfs(0, vis, operations, numbers);
    }
    
    public static void main(String args[]){
        File file = new File("./input.txt");
        String everything;
        
        try(Scanner sc = new Scanner(file)){
            everything = sc.nextLine();
        }
        catch(Exception e){
            return;
        }
        
        String[] operations = everything.split(" ");
        Set<Integer> numbers = new HashSet<Integer>();
        
        solve_part_1(operations, numbers)
        solve_part_2(operations, numbers);
        
        long res = 0;
        for(Integer i: numbers){ 
            res += i;
        }
        System.out.println(res);
    }
} 