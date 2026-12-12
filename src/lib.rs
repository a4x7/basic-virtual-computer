pub enum Register{
    Pc,
    Ac,
    Ar,
    Ir,
    Dr,
}
pub enum Argument<'a>{
    Reg(&'a Register),
    Immediate(usize),
    Indirect(&'a Argument<'a>),
}
struct CPU{
    pc: usize,
    ac: usize,
    ar: usize,
    ir: usize,
    dr: usize,
    zf: bool,
    mem: Vec<usize>,
}

impl CPU{
    fn new(memsize: usize) -> CPU{
        CPU{
            pc: 0,
            ac: 0,
            ar: 0,
            ir: 0,
            dr: 0,
            zf: false,
            mem: vec![0; memsize],
        }
    }
    fn ret_reg(&mut self, r: &Register) -> &mut usize{
        match r{
            Register::Pc => &mut self.pc,
            Register::Ac => &mut self.ac,
            Register::Ar => &mut self.ar,
            Register::Ir => &mut self.ir,
            Register::Dr => &mut self.dr,
        }
    }
    fn inc(&mut self, r: &Register){
        *self.ret_reg(r) += 1;
    }
    fn mov(&mut self, r1: &Argument, r2: &Argument){
        let val;
        match r2{
            &Argument::Reg(regis) => {
                val = *self.ret_reg(regis);
            },
            Argument::Immediate(valu) => val = *valu,
            &Argument::Indirect(&Argument::Reg(regis)) => {
                let idx: usize = *self.ret_reg(regis);
                val = self.mem[idx];
            }
            &Argument::Indirect(Argument::Immediate(valu)) => val = self.mem[*valu],
            &Argument::Indirect(&Argument::Indirect(arg)) =>{
                self.mov(r1, arg);
                return;
            }
        }
        match r1{
            &Argument::Reg(regis) => {
                *self.ret_reg(regis) = val;
            }
            Argument::Immediate(_) => panic!(),
            &Argument::Indirect(&Argument::Reg(regis)) => {
                let idx = *self.ret_reg(regis);
                self.mem[idx] = val;
            }
            &Argument::Indirect(Argument::Immediate(valu)) => self.mem[*valu] = val,
            &Argument::Indirect(&Argument::Indirect(arg)) =>{
                self.mov(r1, arg);
                return;
            }
        }
    }
    fn add(&mut self, r1: &Argument, r2: &Argument){    
        let val;
        match r2{
            &Argument::Reg(regis) => {
                val = *self.ret_reg(regis);
            },
            Argument::Immediate(valu) => val = *valu,
            &Argument::Indirect(&Argument::Reg(regis)) => {
                let idx = *self.ret_reg(regis);
                val = self.mem[idx];
            }
            &Argument::Indirect(Argument::Immediate(valu)) => val = self.mem[*valu],
            &Argument::Indirect(&Argument::Indirect(arg)) =>{
                self.mov(r1, arg);
                return;
            }
        }
        match r1{
            &Argument::Reg(regis) => {
                let idx = *self.ret_reg(regis);
                self.mem[idx] += val;
            }
            Argument::Immediate(_) => panic!(),
            &Argument::Indirect(&Argument::Reg(regis)) => {
                let idx = *self.ret_reg(regis);
                self.mem[idx] += val;
            }
            &Argument::Indirect(Argument::Immediate(valu)) => self.mem[*valu] += val,
            &Argument::Indirect(&Argument::Indirect(arg)) =>{
                self.add(r1, arg);
                return;
            }
        }
    }
    fn cmp(&mut self, r1: &Register, r2: &Argument){
        let val1;
        match r2{
            Argument::Reg(regis) => {
                val1 = *self.ret_reg(regis)
            },
            Argument::Immediate(valu) => val1 = *valu,
            &Argument::Indirect(&Argument::Reg(regis)) => {
                let idx = *self.ret_reg(regis);
                val1 = self.mem[idx];
            }
            &Argument::Indirect(Argument::Immediate(valu)) => val1 = self.mem[*valu],
            &Argument::Indirect(&Argument::Indirect(arg)) =>{
                self.cmp(r1, arg);
                return;
            }
        }
        let val2;
        val2 = *self.ret_reg(r1);
        if val2 == val1{
            self.zf = true;
        } else{
            self.zf = false;
        }
    }
    fn jmp(&mut self, n: &usize){
        self.pc = *n
    }
    fn je(&mut self, n: &usize){
        if self.zf == true{
            self.pc = *n
        }
    }
    fn jne(&mut self, n: &usize){
        if self.zf == false{
            self.pc = *n
        }
    }
    fn reset(&mut self){
        *self =  CPU::new(self.mem.len());
    }
}

pub struct Comp<'a>{
    cpu: CPU,
    pub code: Vec<(&'static str, Vec<Argument<'a>>)>,
}

impl<'a> Comp<'a>{
    pub fn new(memsize: usize) -> Self{
        Comp{
            cpu: CPU::new(memsize),
            code: Vec::new(),
        }
    }
    pub fn run(&mut self){
        self.cpu.reset();
        while self.cpu.pc < self.code.len(){
            self.cpu.mov(&Argument::Reg(&Register::Ir), &Argument::Reg(&Register::Pc));
            self.cpu.inc(&Register::Pc);
            match self.code[self.cpu.ir].0{
                "inc" => {
                    match self.code[self.cpu.ir].1.get(0) {
                        Some(&Argument::Reg(x)) => self.cpu.inc(x),
                        _ => panic!(),
                    }
                },
                "add" => {
                    match (self.code[self.cpu.ir].1.get(0), self.code[self.cpu.ir].1.get(1)) {
                        (Some(argument1), Some(argument2)) => self.cpu.add(argument1, argument2),
                        (Some(argument1), None) => self.cpu.add(&Argument::Reg(&Register::Ac), argument1),
                        _ => panic!(),
                    }
                },
                "mov" => {
                    match (self.code[self.cpu.ir].1.get(0), self.code[self.cpu.ir].1.get(1)) {
                        (Some(argument1), Some(argument2)) => self.cpu.mov(argument1, argument2),
                        (Some(argument1), None) => self.cpu.mov(&Argument::Reg(&Register::Ac), argument1),
                        _ => panic!(),
                    }
                }
                "jmp" => {
                    match self.code[self.cpu.ir].1.get(0) {
                        Some(Argument::Immediate(n)) => self.cpu.jmp(n),
                        _ => panic!(),
                    }
                },
                "cmp" =>{
                    match (self.code[self.cpu.ir].1.get(0), self.code[self.cpu.ir].1.get(1)) {
                        (Some(&Argument::Reg(x)), Some(argument2)) => self.cpu.cmp(x, argument2),
                        _ => panic!(),
                    }
                }
                "je" =>{
                    match self.code[self.cpu.ir].1.get(0) {
                        Some(Argument::Immediate(n)) => self.cpu.je(n),
                        _ => panic!(),
                    }
                }
                "jne" =>{
                    match self.code[self.cpu.ir].1.get(0) {
                        Some(Argument::Immediate(n)) => self.cpu.jne(n),
                        _ => panic!(),
                    }
                }
                _ => panic!(),
            }
        }
    }
}

impl<'a> core::fmt::Display for Comp<'a>{
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result{
        write!(f, "CPU Registers:\n    PC: {}\n    IR: {}\n    AC: {}\n    AR: {}\n    DR: {}\n",
            self.cpu.pc,
            self.cpu.ir,
            self.cpu.ac,
            self.cpu.ar,
            self.cpu.dr)?;
        write!(f, "Memory Layout:\n")?;
        for i in self.cpu.mem.iter(){
            write!(f, "{} ", i)?; 
        }
        Ok(())
    }
}
