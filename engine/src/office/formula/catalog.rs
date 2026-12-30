//! Shared by the evaluator, formula completion and the insert-function menu.
pub struct Function {
    pub name: &'static str,
    pub description: &'static str,
    pub arguments: &'static str,
    pub example: &'static str,
}
macro_rules! functions {
    ($( $name:literal, $desc:literal, $args:literal, $example:literal; )*) => {
        pub const FUNCTIONS: &[Function] = &[$(Function {name:$name,description:$desc,arguments:$args,example:$example}),*];
        pub(super) fn lookup(name: &str) -> Option<&'static str> {
            match name { $($name => Some($name),)* _ => None }
        }
    }
}
functions! {
    "SUM", "求和", "数值1,[数值2],…", "SUM(A2:A100)";
    "SUMIF", "单条件求和", "条件区域,条件,[求和区域]", "SUMIF(A2:A20,\"已完成\",B2:B20)";
    "SUMIFS", "多条件求和", "求和区域,条件区域1,条件1,…", "SUMIFS(C2:C20,A2:A20,\"上海\",B2:B20,\">0\")";
    "COUNT", "数值计数", "数值1,[数值2],…", "COUNT(A2:A10)";
    "COUNTIF", "单条件计数", "条件区域,条件", "COUNTIF(A2:A20,\">0\")";
    "COUNTIFS", "多条件计数", "条件区域1,条件1,…", "COUNTIFS(A2:A10,\">0\",B2:B10,\"是\")";
    "AVERAGE", "平均值", "数值1,[数值2],…", "AVERAGE(B2:B20)";
    "MIN", "最小值", "数值1,[数值2],…", "MIN(A1:A10)";
    "MAX", "最大值", "数值1,[数值2],…", "MAX(A1:A10)";
    "PRODUCT", "乘积", "数值1,[数值2],…", "PRODUCT(A1:A10)";
    "IF", "条件判断", "条件,成立时返回,[不成立时返回]", "IF(A2>0,\"有\",\"无\")";
    "IFERROR", "错误处理", "表达式,出错时返回", "IFERROR(A2/B2,0)";
    "AND", "逻辑与 · 所有条件成立", "条件1,[条件2],…", "AND(A1>0,B1>0)";
    "OR", "逻辑或 · 任一条件成立", "条件1,[条件2],…", "OR(A1>0,B1>0)";
    "ROUND", "四舍五入", "数值,保留位数", "ROUND(A2,2)";
    "ABS", "绝对值", "数值", "ABS(A2)";
    "VLOOKUP", "纵向查找", "查找值,查找区域,返回列序号,[匹配方式]", "VLOOKUP(A2,$F$2:$H$100,3,0)";
    "XLOOKUP", "查找并返回对应值", "查找值,查找数组,返回数组,[未找到],[匹配],[搜索]", "XLOOKUP(A2,F2:F100,H2:H100,\"未找到\")";
    "TEXT", "按日期格式转为文本", "数值,格式代码", "TEXT(B2,\"yyyy-mm-dd hh:mm:ss\")";
    "TEXTJOIN", "用分隔符拼接文本", "分隔符,忽略空值,文本1,[文本2],…", "TEXTJOIN(\",\",TRUE,A2:C2)";
    "SUBSTITUTE", "替换指定文本", "原文本,查找内容,替换内容,[第几次]", "SUBSTITUTE(A2,\"'\",\"''\")";
}

#[test]
fn catalog_examples_are_evaluable() {
    use super::*;
    let mut sh = Sheet::default();
    for c in 0..8 {
        sh.set((1, c), "1".into());
    }
    let mut names = HashSet::new();
    for f in FUNCTIONS {
        assert!(names.insert(f.name));
        assert!(f.example.starts_with(&format!("{}(", f.name)));
        sh.set((0, 10), format!("={}", f.example));
        assert!(Calc::new(&sh).value((0, 10)).is_ok(), "{}", f.example);
    }
}
