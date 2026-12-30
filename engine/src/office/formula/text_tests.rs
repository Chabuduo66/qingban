use super::*;

#[test]
fn marketing_insert_with_dates_and_update_clause() {
    let mut template = Sheet::default();
    template.name = "SQL模板".into();
    template.set((0, 0), "字段列表".into());
    template.set((1, 0), "flag=VALUES(flag)".into());
    let siblings = [template];
    let mut sheet = Sheet::default();
    let mut args = Vec::new();
    let mut values = Vec::new();
    for c in 1..=67 {
        let col = super::super::sheet::column(c);
        let expr = match col.as_str() {
            "BF" | "BG" => format!(r#""'"&TEXT({col}3,"yyyy-mm-dd hh:mm:ss")&"'""#),
            "BJ" => "BJ3".into(),
            _ => format!(r#""'"&SUBSTITUTE(SUBSTITUTE({col}3,"\","\\"),"'","''")&"'""#),
        };
        args.push(format!(r#"IF({col}3="","NULL",{expr})"#));
        let (raw, expected) = match col.as_str() {
            "BF" => ("25569.5", "'1970-01-01 12:00:00'".into()),
            "BG" => ("25569.999999", "'1970-01-02 00:00:00'".into()),
            "BJ" => ("0", "0".into()),
            "BP" => ("1", "'1'".into()),
            _ => (col.as_str(), format!("'{col}'")),
        };
        sheet.set((2, c), raw.into());
        values.push(expected);
    }
    sheet.set((2,69),format!(r#"="INSERT INTO tm_pbi_marketing_wide ("&'SQL模板'!$A$1&") VALUES ("&TEXTJOIN(",",TRUE,{})&") ON DUPLICATE KEY UPDATE "&'SQL模板'!$A$2&";""#, args.join(",")));
    for empty in [false, true] {
        if empty {
            sheet.set((2, 58), String::new());
            values[57] = "NULL".into();
        }
        let expected = format!(
            "INSERT INTO tm_pbi_marketing_wide (字段列表) VALUES ({}) ON DUPLICATE KEY UPDATE flag=VALUES(flag);",
            values.join(",")
        );
        let results = Results::new();
        let mut calc = Calc::grid(&sheet, &[], &siblings, &results);
        assert_eq!(calc.value((2, 69)).as_ref().err(), None);
        assert_eq!(calc.display((2, 69)), expected);
        let mut background = Calc::with_siblings(&sheet, &[], &siblings);
        assert_eq!(
            background.tracked_value((2, 69)).0,
            Ok(Scalar::Text(expected))
        );
    }
}

#[test]
fn text_functions_preserve_empty_fields_and_bound_expansion() {
    let mut sheet = Sheet::default();
    sheet.set((0, 0), "甲".into());
    sheet.set((0, 2), "0".into());
    sheet.set((0, 3), "中".repeat(16384));
    let mut check = |formula: &str, expected: Eval| {
        sheet.set((1, 0), formula.into());
        assert_eq!(Calc::new(&sheet).value((1, 0)), expected, "{formula}");
    };
    check(
        r#"=TEXTJOIN("|",FALSE,"",A1:C1)"#,
        Ok(Scalar::Text("|甲||0".into())),
    );
    check(
        r#"=TEXTJOIN("|",TRUE,A1:C1,"")"#,
        Ok(Scalar::Text("甲|0".into())),
    );
    check(
        r#"=SUBSTITUTE("甲甲甲","甲","乙",2)"#,
        Ok(Scalar::Text("甲乙甲".into())),
    );
    check(r#"=SUBSTITUTE("甲","甲","乙",0)"#, Err(Value));
    check(r#"=TEXTJOIN("",TRUE,D1,D1)"#, Err(Value));
    check(r#"=SUBSTITUTE(D1,"中",D1)"#, Err(Value));
    check(r#"=TEXTJOIN(",",TRUE,A1,1/0)"#, Err(Divide));
    check(
        r#"=TEXT(25569.5,"yyyy-mm-dd HH:mm:ss")"#,
        Ok(Scalar::Text("1970-01-01 12:00:00".into())),
    );
    check(
        r#"=TEXT("2026-12-30 12:45:23","yyyy-mm-dd hh:mm:ss")"#,
        Ok(Scalar::Text("2026-12-30 12:45:23".into())),
    );
    check(r#"=TEXT(1/0,"yyyy-mm-dd")"#, Err(Divide));
    check(&format!("=1{}", "+1".repeat(300)), Err(Limit));
    let args = format!("SUM(1{})", ",1".repeat(99));
    check(&format!("=SUM({})", vec![args; 42].join(",")), Err(Limit));
}

#[test]
fn sql_textjoin_across_68_columns() {
    let mut template = Sheet::default();
    template.name = "SQL模板".into();
    template.set((0, 0), "字段列表".into());
    let mut sheet = Sheet::default();
    sheet.set((2, 1), r"O'Brien\华南".into());
    sheet.set((2, 2), "0".into());
    sheet.set((2, 68), "传祺".into());
    let args = (1..=68)
        .map(|c| {
            let col = super::super::sheet::column(c);
            format!(
                r#"IF({col}3="","NULL","'"&SUBSTITUTE(SUBSTITUTE({col}3,"\","\\"),"'","''")&"'")"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let formula = format!(
        r#"="INSERT INTO t ("&'SQL模板'!$A$1&") VALUES ("&_xlfn.TEXTJOIN(",",TRUE,{args})&");""#
    );
    sheet.set((2, 69), formula);
    let siblings = [template];
    let expected = format!(
        r"INSERT INTO t (字段列表) VALUES ('O''Brien\\华南','0',{}'传祺');",
        "NULL,".repeat(65)
    );
    let mut calc = Calc::with_siblings(&sheet, &[], &siblings);
    let (value, deps) = calc.tracked_value((2, 69));
    assert_eq!(value, Ok(Scalar::Text(expected.clone())));
    assert!(deps.affected((2, 68)) && deps.affected((2, 3)));
    assert_eq!(
        Calc::grid(&sheet, &[], &siblings, &Results::new()).display((2, 69)),
        expected
    );
}
