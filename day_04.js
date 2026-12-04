const fs= require('fs')

const barcodes = fs.readFileSync('./input.txt').toString().split("\n");
var ans = 0;

function check(len, str){
    var mask = '?'.repeat(len);
    
    for(let i = 0; i < str.length; i+=len){
        for(let j=0; j < len; j++){
            if(i+j < str.length && str[i+j] != '?' && mask[j] != str[i+j]){
                if(mask[j] != '?' ){
                    return false;
                }
                mask[j] = str[i+j];
            }
        }
    }
    
    return true;
}
let finalBarcode = "";
barcodes.forEach((barcode)=>{
    finalBarcode += barcode;
    
    let res = barcode.length;
    for(let i = 1; i<barcode.length; i++){
        if(check(i, barcode)){
            res = i;
            break;
        }
    }
    
    ans += res;
});


console.log("part 1:", ans);
for(let i = 1; i<=finalBarcode.length; i++){
    if(check(i, finalBarcode)){
        console.log("part 2:", i);
        break;
    }
}