use super::Demangler;
use super::demangle_owned;

fn expect(mangled: &str, demangled: &str) {
    pretty_assertions::assert_eq!(
        demangle_owned(mangled).as_deref(),
        Some(demangled),
        "{mangled}"
    );
}

#[test]
fn demangles() {
    expect("_ZN3Foo3barEv", "Foo::bar");
    expect("_Z3foov", "foo");
    expect("_Z12_GLOBAL__N_1", "(anonymous namespace)");
    expect("_ZN12_GLOBAL__N_13fooEv", "(anonymous namespace)::foo");
    expect(
        "_ZN3Foo12_GLOBAL__N_13barEv",
        "Foo::(anonymous namespace)::bar",
    );
    expect(
        "_ZN12_GLOBAL__N_112_GLOBAL__N_11xEv",
        "(anonymous namespace)::(anonymous namespace)::x",
    );
    expect("_ZTVN3Foo3BarE", "{vtable(Foo::Bar)}");
    expect("_ZN3FooIiLm4EE3barEv", "Foo<int, (unsigned long)4>::bar");
    expect(
        "_ZNSt6vectorIiE9push_backERKi",
        "std::vector<int>::push_back",
    );
    expect(
        "_ZNSt6vectorIS_IiEE4sizeEv",
        "std::vector<std::vector<int> >::size",
    );
    expect("_ZN3FooC1Ev", "Foo::Foo");
    expect("_ZN3FooD1Ev", "Foo::~Foo");
    expect("_ZNK3Foo3barEv", "Foo::bar");
    expect("_ZN3FooUt_3barEv", "Foo::{unnamed type#1}::bar");
    expect("_ZZN3Foo3barEvE3baz", "Foo::bar()::baz");
    expect("_ZZN3FooC1EDnE3bar", "Foo::Foo(std::nullptr_t)::bar");
    expect("_ZN3FooUlvE_3barEv", "Foo::{lambda()#1}::bar");
    expect("_ZN3FooUlvE_clEv", "Foo::{lambda()#1}::operator()");
    expect("_ZN3FooUlT_E_clEi", "Foo::{lambda(auto)#1}::operator()");
    expect(
        "_ZN3FooUlT_T0_E_clEii",
        "Foo::{lambda(auto, auto)#1}::operator()",
    );
    expect("_ZN3FooUlPT_E_clEPi", "Foo::{lambda(auto*)#1}::operator()");
    expect(
        "_ZN3FooUlRKT_E_clERKi",
        "Foo::{lambda(auto const&)#1}::operator()",
    );
    expect(
        "_ZN3FooUlSt6vectorIT_EE_clEv",
        "Foo::{lambda(std::vector<auto>)#1}::operator()",
    );
    expect("_ZN3Foo3barIiEUlT_E_Ev", "Foo::bar<int>::{lambda(auto)#1}");
    expect(
        "_ZZN3Foo3barEvENUlT_E_4callEv",
        "Foo::bar()::{lambda(auto)#1}::call",
    );
    expect("_ZZN3Foo3barIiE3bazET_E1x", "Foo::bar<int>::baz(int)::x");
    expect("_ZN3FooaSERS_", "Foo::operator=");
    expect("_ZN3FoonwEm", "Foo::operator new");
    expect("_ZN3FoocviEv", "Foo::operator int");
    expect("_ZNO3Foo3barEv", "Foo::bar &&");
    expect("_ZZNK3Foo3barEvE3baz", "Foo::bar() const::baz");
    expect(
        "_ZZN3Foo3barEvENKUlvE_clEv",
        "Foo::bar()::{lambda()#1}::operator() const",
    );
    expect(
        "_ZThn8_N3Foo3barEv",
        "{virtual override thunk({offset(-8)}, Foo::bar)}",
    );
    expect(
        "_ZTcv0_n16_h8_N3Foo3barEv",
        "{virtual override thunk({virtual offset(0, -16)}, {offset(8)}, Foo::bar)}",
    );
    expect("_Z1fIN3Foo3BarERKS1_Ev", "f<Foo::Bar, Foo::Bar const&>");
    expect(
        "_ZGVZN3Foo3barEvE3baz",
        "guard variable for Foo::bar()::baz",
    );
    expect(
        "_ZN3Foo3barIZN3Bar3bazIcEEvRNS_4ListIT_EEEUlvE_EEv",
        "Foo::bar<Bar::baz<char>(Foo::List<char>&)::{lambda()#1}>",
    );
    expect("_ZN3Foo5applyIJ3Bar3BazEEEv", "Foo::apply<Bar, Baz>");
    expect("_Z1fIA_cEv", "f<char []>");
    expect("_Z1fIA10_iEv", "f<int [10]>");
    expect("_Z1fIRA12_KcEv", "f<char const (&) [12]>");
    expect("_Z1fIPFbRKiS1_EEv", "f<bool (*)(int const&, int const&)>");
    expect("_Z1fIM3FooFvvEE", "f<void (Foo::*)()>");
    expect("_Z1fIM3FooKFbvEE", "f<bool (Foo::*)() const>");
    expect("_Z1fIM3FooFiEE", "f<int (Foo::*)()>");
    expect("_Z1fIM3FooFiiEE", "f<int (Foo::*)(int)>");
    expect("_Z1fIM3FooiE", "f<int Foo::*>");
    expect(
        "_ZTIMN4llvm4json6ObjectEKFSt8optionalINS_9StringRefEES3_E",
        "typeinfo for std::optional<llvm::StringRef> (llvm::json::Object::*)(llvm::StringRef) const",
    );
    expect("_Z1fIXadL_ZN3Foo3barEiEEEv", "f<&Foo::bar(int)>");
    expect("_Z1fIXgtLi1ELi2EEEv", "f<((1)>(2))>");
    expect("_ZN3FooD0B8nn180100Ev", "Foo::~Foo[abi:nn180100]");
    expect("_ZN3Foo3barB3abcEv", "Foo::bar[abi:abc]");
}

#[test]
fn reuses_its_buffers() {
    let mut demangler = Demangler::new();
    let first = demangler.demangle("_ZN3Foo3barEv").unwrap().to_string();
    let second = demangler.demangle("_ZN3FooC1Ev").unwrap().to_string();
    assert_eq!(first, "Foo::bar");
    assert_eq!(second, "Foo::Foo");
    expect(
        "_ZNSt6vectorIS_IiEE4sizeEv",
        "std::vector<std::vector<int> >::size",
    );
}

#[test]
fn rejects_what_it_does_not_implement() {
    assert_eq!(demangle_owned("malloc"), None);
    assert_eq!(demangle_owned("_RNvC3foo3bar"), None);
    assert_eq!(demangle_owned("_ZN3Foov1abcE"), None);
    assert_eq!(demangle_owned("_ZN3Foo5valueE"), None);
    assert_eq!(demangle_owned("_ZN13_$LT$test$GT$E"), None);
    assert_eq!(demangle_owned("_ZN3foo3bar17h0123456789abcdefE"), None);
    assert_eq!(demangle_owned("_ZN3foo3barE.llvm.1234"), None);
    assert_eq!(demangle_owned("__ZN3foo3barE"), None);
    assert_eq!(demangle_owned("ZN3foo3barE"), None);
    assert_eq!(demangle_owned("_ZN3foo3barE.cold"), None);
    assert_eq!(demangle_owned("_ZN3fooE.llvm.12G"), None);
    assert_eq!(demangle_owned("_ZN12_GLOBAL__N_1E"), None);
    assert_eq!(demangle_owned("_ZN12_GLOBAL__N_13fooE"), None);
}

#[test]
fn preserves_rust_legacy_rejection() {
    let cases = [
        ("_ZN3Foo3barEv", Some("Foo::bar")),
        ("_ZN3foo3barEv.llvm.1234", Some("foo::bar")),
        ("_ZN3foo3barEv.cold", Some("foo::bar")),
        ("__ZN3foo3barEv", Some("foo::bar")),
        ("_ZNK3Foo3barE", Some("Foo::bar")),
        ("_ZNR3Foo3barE", Some("Foo::bar &")),
        ("_ZNH3FooE", Some("Foo")),
        ("_ZN3Foo3barB3abcE", Some("Foo::bar[abi:abc]")),
        ("_ZTVN3FooE", Some("{vtable(Foo)}")),
        ("_ZN6.llvm.E", Some(".llvm.")),
        ("_ZN6.llvm.EE", Some(".llvm.")),
        ("_ZN3fooM3barE", Some("foo::bar")),
        ("_ZNL3fooE", Some("foo")),
        ("_ZN3fooE@@LLVM_21.1", Some("foo")),
        ("_ZN3fooEi.llvm.AB", Some("foo")),
        ("_ZNSt3fooE", Some("std::foo")),
        ("_ZN3fooC1Ev", Some("foo::foo")),
        ("_ZN3FooIiE3barEv", Some("Foo<int>::bar")),
        (
            "_ZN12_GLOBAL__N_13fooEv",
            Some("(anonymous namespace)::foo"),
        ),
        ("_ZN3fooE.llvm.not.llvm.AB", None),
        ("_ZN3fooEv.llvm.ZZ.llvm.AB", Some("foo")),
    ];
    for (symbol, expected) in cases {
        if let Some(expected) = expected {
            expect(symbol, expected);
        } else {
            assert!(demangle_owned(symbol).is_none(), "{symbol}");
        }
        if super::legacy::is_rust_legacy_symbol(symbol) {
            assert!(expected.is_none(), "{symbol}");
        }
    }
    let utf = format!("_ZN{}föoE", "föo".len());
    expect(&utf, "föo");
    assert!(!super::legacy::is_rust_legacy_symbol(&utf));
}
#[test]
fn limits_argument_pack_depth() {
    let mut demangler = Demangler::new();
    let depth = super::MAX_DEPTH as usize * 2;
    let name = format!("_Z1fI{}i{}Evv", "J".repeat(depth), "E".repeat(depth));
    assert!(demangler.demangle(&name).is_none());
    expect("_Z1fIJiEEvv", "f<int>");
}

#[test]
fn nested_pack_expansions_are_not_exponential() {
    let name = format!("_Z1fI{}iEvv", "Dp".repeat(100));
    expect(&name, &format!("f<int{}>", "...".repeat(100)));
}

#[test]
fn expands_parameter_packs() {
    expect("_ZZ1fIJicEEvDpT_E1x", "f<int, char>(int, char)::x");
    expect("_ZZ1fIJiEEvDpT_E1x", "f<int>(int)::x");
    expect("_ZZ1fIJEEvDpT_E1x", "f<>()::x");
    expect("_ZZ1gIJicEEvDpPT_E1x", "g<int, char>(int*, char*)::x");
    expect("_ZZ1gIJicEEvDpOT_E1x", "g<int, char>(int&&, char&&)::x");
    expect("_ZZ1gIJEEvDpPT_E1x", "g<>()::x");
    expect("_ZZ1hIJicEEv1AIJDpT_EEE1x", "h<int, char>(A<int, char>)::x");
    expect("_ZZ1hIJEEv1AIJDpT_EEE1x", "h<>(A<>)::x");
    expect(
        "_ZZ1kIJicEEv1AIJDpPT_EEE1x",
        "k<int, char>(A<int*, char*>)::x",
    );
    expect("_ZZ1kIJEEv1AIJDpPT_EEE1x", "k<>(A<>)::x");
    expect("_ZZ1mIJicEEvDpT_iE1x", "m<int, char>(int, char, int)::x");
    expect("_ZZ1mIJEEvDpT_iE1x", "m<>(int)::x");
    expect("_ZZ1nIJicEEviDpT_E1x", "n<int, char>(int, int, char)::x");
    expect("_ZZ1nIJEEviDpT_E1x", "n<>(int)::x");
    expect("_ZZ1fIJicEEv1AIDpT_EE1x", "f<int, char>(A<int, char>)::x");
    expect("_ZZ1fIiEvDpiE1x", "f<int>(int...)::x");
    expect(
        "_ZZ1fIJicEEvDpRKT_E1x",
        "f<int, char>(int const&, char const&)::x",
    );
    expect("_ZN3Foo5applyIJ3Bar3BazEEEv", "Foo::apply<Bar, Baz>");
}

#[test]
fn empty_pack_expansion_keeps_substitution_numbers() {
    expect("_ZZ1fIJEEvDp1AIT_E1B1C1DS0_E1x", "f<>(B, C, D, A)::x");
    expect("_ZZ1fIJEEvDp1AIT_E1B1C1DS4_E1x", "f<>(B, C, D, B)::x");
    expect("_ZZ1fIJEEvDpN1A1BIT_EENS1_IcEEE1x", "f<>(A::B<char>)::x");
    // `N::M::A` extends the text of the parameter before it.
    expect("_ZZ1fIJEEvN1N1MEDpNS1_1AIT_EEE1x", "f<>(N::M)::x");
    expect(
        "_ZZ1fIJEEvN1N1MEDpNS1_1AIT_EES2_E1x",
        "f<>(N::M, N::M::A)::x",
    );
}

#[test]
fn unprinted_list_item_keeps_its_substitutions() {
    // `S0_` is an empty pack. `S0_<A>` prints nothing, but `S2_` names its `A`.
    expect("_ZZ1fIJEEvPFvDpT_S0_I1AES2_EE1x", "f<>(void (*)(A))::x");
}

#[test]
fn literal_of_dependent_type_keeps_its_cast() {
    expect("_ZZ1fIiEv1AILT_3EEE1x", "f<int>(A<(int)3>)::x");
    expect("_ZZ1fIbEv1AILT_1EEE1x", "f<bool>(A<(bool)1>)::x");
    expect("_ZZ1fIdEv1AILT_3ff0EEE1x", "f<double>(A<(double)3ff0>)::x");
    expect(
        "_ZZ1fIJidEEvDp1AILT_3EEE1x",
        "f<int, double>(A<(int)3>, A<(double)3>)::x",
    );
    expect("_Z1fIL3int5ES0_Evv", "f<(int)5, int>");
}

#[test]
fn pack_expansion_keeps_earlier_substitutions() {
    expect(
        "_ZZ1fIJidfcEEvDpN1A1BIT_EENS1_IcEEE1x",
        "f<int, double, float, char>(A::B<int>, A::B<double>, A::B<float>, A::B<char>, A::B<char>)::x",
    );
}

#[test]
fn limits_thunk_depth() {
    let mut demangler = Demangler::new();
    let name = format!("_Z{}1fv", "Th0_".repeat(super::MAX_DEPTH as usize * 2));
    assert!(demangler.demangle(&name).is_none());
    expect("_ZTh0_1fv", "{virtual override thunk({offset(0)}, f)}");
}
#[test]
fn rejects_out_of_bounds_source_name_lengths() {
    let mut demangler = Demangler::new();
    for name in [
        format!("_Z{}", usize::MAX),
        format!("_Z{}x", usize::MAX - 1),
        "_Z4foo".to_owned(),
        "_Z0".to_owned(),
    ] {
        assert_eq!(demangler.demangle(&name), None, "{name}");
    }
    expect("_Z3foo", "foo");
}
#[test]
fn preserves_pointer_declarator_order() {
    expect("_Z1fIJRPFvvEEEvv", "f<void (*&)()>");
    expect("_Z1fIJRKPFvvEEEvv", "f<void (* const&)()>");
    expect("_Z1fIJOPFvvEEEvv", "f<void (*&&)()>");
    expect("_Z1fIJPPFvvEEEvv", "f<void (**)()>");
    expect("_Z1fIJRPA3_iEEvv", "f<int (*&) [3]>");
}
#[test]
fn limits_constructor_name_length() {
    let ctor = |len: usize| {
        let class = "A".repeat(len);
        let demangled = demangle_owned(&format!("_ZN{len}{class}C1Ev"));
        demangled.map(|text| text == format!("{class}::{class}"))
    };
    let max = super::BASE_LEN_MAX as usize;
    assert_eq!(ctor(max - 1), Some(true));
    assert_eq!(ctor(max), None);
    assert_eq!(ctor(max + 1), None);
}

#[test]
fn puts_member_pointer_inside_its_group() {
    expect("_Z1fIM1BPFiiEEvv", "f<int (* B::*)(int)>");
    expect("_Z1fIM1BPA3_iEvv", "f<int (* B::*) [3]>");
    expect("_Z1fIM1AM1BFivEEvv", "f<int (B::* A::*)()>");
    expect("_Z1fIM1BFivEEvv", "f<int (B::*)()>");
}

#[test]
fn preserves_expression_parentheses() {
    expect("_Z1fIXplLi1ELi2EEEvv", "f<(1)+(2)>");
    expect("_Z1fIXngLi1EEEvv", "f<-(1)>");
    expect("_Z1fIXmlplLi1ELi2ELi3EEEvv", "f<((1)+(2))*(3)>");
    expect(
        "_ZZ4exprILi2EEv1AIXplT_Li1EEEE3var",
        "expr<2>(A<(2)+(1)>)::var",
    );
}
#[test]
fn qualifies_complete_nested_types() {
    expect(
        "_Z1fIJN3Foo3BarENS1_3BazERKS2_EEvv",
        "f<Foo::Bar, Foo::Bar::Baz, Foo::Bar::Baz const&>",
    );
    expect(
        "_Z1fIN3Foo3BarENS1_3BazERKS2_Ev",
        "f<Foo::Bar, Foo::Bar::Baz, Foo::Bar::Baz const&>",
    );
    expect(
        "_Z1fIN3Foo3BarENS1_3BazERS2_Ev",
        "f<Foo::Bar, Foo::Bar::Baz, Foo::Bar::Baz&>",
    );
    expect(
        "_Z1fIN3Foo3BarENS1_3BazEPS2_Ev",
        "f<Foo::Bar, Foo::Bar::Baz, Foo::Bar::Baz*>",
    );
    expect(
        "_Z1fIN3Foo3BarENS1_3BazERVKS2_Ev",
        "f<Foo::Bar, Foo::Bar::Baz, Foo::Bar::Baz const volatile&>",
    );
    expect(
        "_Z1fIN3Foo3BarENS1_IiE3BazERKS3_Ev",
        "f<Foo::Bar, Foo::Bar<int>::Baz, Foo::Bar<int>::Baz const&>",
    );
}
#[test]
fn prints_exception_specifications() {
    expect(
        "_ZN4llvm8erase_ifINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPDoFiiEEEvRT_T0_",
        "llvm::erase_if<std::__cxx11::basic_string<char, std::char_traits<char>, std::allocator<char> >, int (*)(int) noexcept>",
    );
    expect("_Z1fIPDoFiiEE", "f<int (*)(int) noexcept>");
    expect("_ZZ1fPDoFiiEE1x", "f(int (*)(int) noexcept)::x");
    expect("_Z1fIPDOLb1EEFiiEE", "f<int (*)(int) noexcept(true)>");
    expect("_ZZ1fPDOLb1EEFiiEE1x", "f(int (*)(int) noexcept(true))::x");
    expect("_Z1fIPDwiEFvvEE", "f<void (*)() throw(int)>");
    expect("_Z1fIPDwiiEFvvEE", "f<void (*)() throw(int, int)>");
    expect("_Z1fIKDoFvvEE", "f<void () noexcept const>");
    expect("_Z1fIM3FooKDoFvvEE", "f<void (Foo::*)() noexcept const>");
    expect("_Z1fIM3FooKDoFvvREE", "f<void (Foo::*)() noexcept const &>");
    expect("_Z1fIPDoFvvREE", "f<void (*)() noexcept &>");
    expect("_Z1fIRDoFvvEE", "f<void (&)() noexcept>");
    expect("_Z1fIPKDwiEFvvEE", "f<void (*)() throw(int) const>");
    expect("_Z1fIPDxFvvEE", "f<void (*)() transaction_safe>");
    expect("_Z1fIPDoDxFvvEE", "f<void (*)() transaction_safe noexcept>");
}

#[test]
fn keeps_qualifiers_on_member_function_types() {
    expect("_Z1fIJM1DKFvN1N1TEEEEvv", "f<void (D::*)(N::T) const>");
    expect("_Z1fIJM1DVFvN1N1TEEEEvv", "f<void (D::*)(N::T) volatile>");
    expect(
        "_Z1fIJM1DVKFvN1N1TEEEEvv",
        "f<void (D::*)(N::T) const volatile>",
    );
    expect("_Z1fIJM1DFvN1N1TEREEEvv", "f<void (D::*)(N::T) &>");
    expect("_Z1fIJM1DKFvN1N1TEOEEEvv", "f<void (D::*)(N::T) const &&>");
    expect(
        "_Z1fIJM1DKFvKN1N1TEEEEvv",
        "f<void (D::*)(N::T const) const>",
    );
}
#[test]
fn preserves_literal_operator_names() {
    expect("_Zli4_fooe", "operator\"\" _foo");
    expect("_ZN1Nli4_fooEe", "N::operator\"\" _foo");
    expect(
        "_Zli4_numIJLc49ELc50EEEiv",
        "operator\"\" _num<(char)49, (char)50>",
    );
}
