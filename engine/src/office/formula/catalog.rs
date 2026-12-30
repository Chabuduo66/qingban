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
    }
}
functions! {
    "SUM", "求和", "数值或区域, …", "SUM(B2:B20)";
    "AVERAGE", "求平均值", "数值或区域, …", "AVERAGE(B2:B20)";
    "COUNT", "统计数字个数", "数值或区域, …", "COUNT(C2:C100)";
    "COUNTA", "统计非空单元格", "值或区域, …", "COUNTA(A2:A100)";
    "MAX", "最大值", "数值或区域, …", "MAX(C2:C30)";
    "MIN", "最小值", "数值或区域, …", "MIN(C2:C30)";
    "IF", "条件判断", "条件, 成立时的值, [否则]", "IF(B2>=60,\"通过\",\"待复核\")";
    "SUMIF", "按条件求和", "条件区域, 条件, [求和区域]", "SUMIF(A2:A30,\"华东\",C2:C30)";
    "SUMIFS", "多条件求和", "求和区域, 条件区域, 条件, …", "SUMIFS(C2:C30,A2:A30,\"华东\",B2:B30,\">0\")";
    "COUNTIF", "按条件计数", "区域, 条件", "COUNTIF(A2:A30,\"完成\")";
    "COUNTIFS", "多条件计数", "条件区域, 条件, …", "COUNTIFS(A2:A30,\"完成\",C2:C30,\">0\")";
    "XLOOKUP", "查找并返回对应内容", "查找值, 查找区域, 返回区域, [未找到], [匹配], [搜索]", "XLOOKUP(A2,D2:D30,E2:E30,\"无匹配\")";
    "ROWS", "区域行数或不重复项数", "区域", "ROWS(UNIQUE(A2:A100))";
    "COLUMNS", "区域列数", "区域", "COLUMNS(A2:D2)";
    "VLOOKUP", "在首列查找", "查找值, 表格, 列序号, [近似匹配]", "VLOOKUP(A2,D2:F30,3,0)";
    "MATCH", "返回匹配位置", "查找值, 区域, [匹配类型]", "MATCH(A2,D2:D100,0)";
    "INDEX", "按行列取值", "区域, 行序号, [列序号]", "INDEX(A2:D50,3,2)";
    "IFERROR", "处理计算错误", "表达式, 出错时返回", "IFERROR(B2/C2,0)";
    "IFNA", "处理未匹配结果", "表达式, 未找到时的值", "IFNA(MATCH(A2,B2:B30,0),\"无匹配\")";
    "ROUND", "四舍五入", "数值, 位数", "ROUND(B2,2)";
    "ABS", "绝对值", "数值", "ABS(B2-C2)";
    "SUBTOTAL", "分类汇总", "函数编号, 区域, …", "SUBTOTAL(109,C2:C30)";
    "SUMPRODUCT", "对应项相乘后求和", "区域, …", "SUMPRODUCT(A2:A30,B2:B30)";
    "SUMSQ", "计算平方和", "数值或区域, …", "SUMSQ(B2:B20)";
    "PRODUCT", "乘积", "数值或区域, …", "PRODUCT(C2:C10)";
    "AND", "条件全部成立", "条件, …", "AND(A2>0,B2>0)";
    "OR", "任一条件成立", "条件, …", "OR(A2>0,B2>0)";
    "AVERAGEIF", "按条件求平均", "条件区域, 条件, [平均区域]", "AVERAGEIF(B2:B30,\">0\")";
    "AVERAGEIFS", "多条件求平均", "平均区域, 条件区域, 条件, …", "AVERAGEIFS(B2:B30,A2:A30,\"华南\")";
    "MAXIFS", "多条件最大值", "数值区域, 条件区域, 条件, …", "MAXIFS(B2:B30,A2:A30,\"通过\")";
    "MINIFS", "多条件最小值", "数值区域, 条件区域, 条件, …", "MINIFS(B2:B30,A2:A30,\"通过\")";
    "COUNTBLANK", "统计空白单元格", "区域", "COUNTBLANK(B2:B100)";
    "HLOOKUP", "在首行查找", "查找值, 表格, 行序号, [近似匹配]", "HLOOKUP(A2,D1:G5,3,0)";
    "XMATCH", "按指定方式返回匹配位置", "查找值, 区域, [匹配模式], [搜索模式]", "XMATCH(A2,D2:D50,0)";
    "LEN", "文本长度", "文本", "LEN(A2)";
    "LEFT", "从左截取", "文本, [字符数]", "LEFT(A2,3)";
    "RIGHT", "从右截取", "文本, [字符数]", "RIGHT(A2,4)";
    "MID", "截取中间文字", "文本, 起始位置, 字符数", "MID(A2,2,5)";
    "TRIM", "清除多余空格", "文本", "TRIM(A2)";
    "CLEAN", "删除不可打印字符", "文本", "CLEAN(A2)";
    "UPPER", "转为大写", "文本", "UPPER(A2)";
    "LOWER", "转为小写", "文本", "LOWER(A2)";
    "SUBSTITUTE", "替换指定文本", "原文本, 查找内容, 替换内容, [第几次]", "SUBSTITUTE(A2,\"-\",\"\")";
    "REPLACE", "按位置替换", "文本, 起始位置, 字符数, 新文本", "REPLACE(A2,4,4,\"****\")";
    "FIND", "定位文本，区分大小写", "查找文本, 文本, [起始位置]", "FIND(\"-\",A2)";
    "SEARCH", "定位文本，忽略大小写", "查找文本, 文本, [起始位置]", "SEARCH(\"a\",A2)";
    "VALUE", "将文本转为数字", "文本", "VALUE(A2)";
    "EXACT", "区分大小写比较文本", "文本1, 文本2", "EXACT(A2,B2)";
    "CONCAT", "合并文本和区域", "文本或区域, …", "CONCAT(A2:C2)";
    "CONCATENATE", "连接各段文本", "文本, …", "CONCATENATE(A2,\"-\",B2)";
    "TEXT", "按数字、日期或补零格式转为文本", "数值, 格式代码", "TEXT(B2,\"#,##0.00\")";
    "TEXTJOIN", "按分隔符连接", "分隔符, 忽略空白, 文本或区域, …", "TEXTJOIN(\"、\",1,A2:C2)";
    "IFS", "多条件判断", "条件, 对应值, …", "IFS(B2>=90,\"优秀\",B2>=60,\"通过\",1,\"复核\")";
    "NOT", "逻辑取反", "条件", "NOT(A2=B2)";
    "ISNUMBER", "判断是否为数字", "值", "ISNUMBER(A2)";
    "ISTEXT", "判断是否为文本", "值", "ISTEXT(A2)";
    "ISBLANK", "判断是否为空白", "值", "ISBLANK(A2)";
    "ISERROR", "判断是否出错", "值", "ISERROR(A2/B2)";
    "ISNA", "判断是否未匹配", "值", "ISNA(MATCH(A2,C2:C30,0))";
    "INT", "向下取整", "数值", "INT(B2)";
    "MOD", "求余数", "被除数, 除数", "MOD(B2,7)";
    "ROUNDUP", "远离零舍入", "数值, 位数", "ROUNDUP(B2,2)";
    "ROUNDDOWN", "向零舍入", "数值, 位数", "ROUNDDOWN(B2,2)";
    "CEILING", "向上取整到指定倍数", "数值, 基数", "CEILING(B2,5)";
    "FLOOR", "向下取整到指定倍数", "数值, 基数", "FLOOR(B2,5)";
    "MROUND", "舍入到最接近的倍数", "数值, 基数", "MROUND(B2,5)";
    "ODD", "远离零取整到奇数", "数值", "ODD(B2)";
    "EVEN", "远离零取整到偶数", "数值", "EVEN(B2)";
    "TRUNC", "截断小数", "数值, [位数]", "TRUNC(B2,2)";
    "SQRT", "平方根", "数值", "SQRT(B2)";
    "POWER", "乘方", "底数, 指数", "POWER(B2,2)";
    "LARGE", "第几大数值", "数值区域, 排名", "LARGE(C2:C50,3)";
    "SMALL", "第几小数值", "数值区域, 排名", "SMALL(C2:C50,3)";
    "MEDIAN", "中位数", "数值或区域, …", "MEDIAN(C2:C30)";
    "RANK", "排名，并列取首位", "数值, 区域, [升序]", "RANK(B2,$B$2:$B$50,0)";
    "RANK.EQ", "排名，并列取首位", "数值, 区域, [升序]", "RANK.EQ(B2,$B$2:$B$50,0)";
    "RANK.AVG", "并列取平均名次", "数值, 区域, [升序]", "RANK.AVG(B2,$B$2:$B$50,0)";
    "STDEV.S", "样本标准差", "数值或区域, …", "STDEV.S(B2:B50)";
    "STDEV.P", "总体标准差", "数值或区域, …", "STDEV.P(B2:B50)";
    "STDEV", "样本标准差", "数值或区域, …", "STDEV(B2:B50)";
    "STDEVP", "总体标准差", "数值或区域, …", "STDEVP(B2:B50)";
    "VAR.S", "样本方差", "数值或区域, …", "VAR.S(B2:B50)";
    "VAR.P", "总体方差", "数值或区域, …", "VAR.P(B2:B50)";
    "VAR", "样本方差", "数值或区域, …", "VAR(B2:B50)";
    "VARP", "总体方差", "数值或区域, …", "VARP(B2:B50)";
    "PERCENTILE", "百分位数，含端点", "数值区域, 比例", "PERCENTILE(B2:B50,0.95)";
    "PERCENTILE.INC", "百分位数，含端点", "数值区域, 比例", "PERCENTILE.INC(B2:B50,0.95)";
    "PERCENTILE.EXC", "百分位数，不含端点", "数值区域, 比例", "PERCENTILE.EXC(B2:B50,0.5)";
    "QUARTILE", "四分位数，含端点", "数值区域, 四分位序号", "QUARTILE(B2:B50,3)";
    "QUARTILE.INC", "四分位数，含端点", "数值区域, 四分位序号", "QUARTILE.INC(B2:B50,3)";
    "QUARTILE.EXC", "四分位数，不含端点", "数值区域, 四分位序号", "QUARTILE.EXC(B2:B50,2)";
    "CORREL", "皮尔逊相关系数", "区域一, 区域二", "CORREL(B2:B50,C2:C50)";
    "DATE", "生成日期序列值", "年, 月, 日", "DATE(2026,12,1)";
    "DATEVALUE", "将日期文本转为日期序列值", "日期文本", "DATEVALUE(\"2026-12-01\")";
    "DATEDIF", "计算年龄、工龄或相隔年月日", "开始日期, 结束日期, 单位", "DATEDIF(DATE(2025,1,1),DATE(2026,12,1),\"M\")";
    "YEAR", "提取年份", "日期", "YEAR(A2)";
    "MONTH", "提取月份", "日期", "MONTH(A2)";
    "DAY", "提取日", "日期", "DAY(A2)";
    "EDATE", "推算相隔月份的日期", "日期, 月数", "EDATE(A2,3)";
    "EOMONTH", "指定月份最后一天", "日期, 月数", "EOMONTH(A2,0)";
    "DAYS", "相隔天数", "结束日期, 开始日期", "DAYS(B2,A2)";
    "WEEKDAY", "返回星期序号", "日期, [编号方式]", "WEEKDAY(A2,2)";
    "TIME", "生成时间序列值", "时, 分, 秒", "TIME(9,30,0)";
    "TIMEVALUE", "将时间文本转为时间序列值", "时间文本", "TIMEVALUE(\"09:30:00\")";
    "HOUR", "提取小时", "时间", "HOUR(TIME(9,30,0))";
    "MINUTE", "提取分钟", "时间", "MINUTE(TIME(9,30,0))";
    "SECOND", "提取秒", "时间", "SECOND(TIME(9,30,45))";
    "ISOWEEKNUM", "ISO 周序号", "日期", "ISOWEEKNUM(DATE(2026,1,1))";
    "WEEKNUM", "一年中的周序号", "日期, [编号方式]", "WEEKNUM(DATE(2026,1,1),2)";
    "WORKDAY", "推算工作日日期", "开始日期, 工作日数, [节假日]", "WORKDAY(DATE(2026,12,1),10)";
    "NETWORKDAYS", "统计工作日数", "开始日期, 结束日期, [节假日]", "NETWORKDAYS(DATE(2026,12,1),DATE(2026,12,31))";
    "WORKDAY.INTL", "自定义周末推算工作日", "开始日期, 工作日数, [周末], [节假日]", "WORKDAY.INTL(DATE(2026,12,1),10,11)";
    "NETWORKDAYS.INTL", "自定义周末统计工作日", "开始日期, 结束日期, [周末], [节假日]", "NETWORKDAYS.INTL(DATE(2026,12,1),DATE(2026,12,31),\"0000011\")";
}
