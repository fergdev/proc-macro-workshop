use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;

#[proc_macro_derive(Builder, attributes(builder))]
pub fn derive(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as syn::DeriveInput);
    eprintln!("AST: {:#?}", ast);

    let name = &ast.ident;
    let bident = syn::Ident::new(&format!("{name}Builder"), name.span());

    match ast.data {
        syn::Data::Struct(a) => derive_struct(name, &bident, &a),
        syn::Data::Enum(_) => unimplemented!("Builder not implemented for enums"),
        syn::Data::Union(_) => unimplemented!("Builder not implemented for unions"),
    }
}

fn derive_struct(
    name: &syn::Ident,
    bident: &syn::Ident,
    struct_data: &syn::DataStruct,
) -> TokenStream {
    fn ty_is_option(ty: &syn::Type) -> Option<&syn::Type> {
        if let syn::Type::Path(ref p) = ty {
            if let syn::PathArguments::AngleBracketed(ref ab) = p.path.segments[0].arguments {
                if ab.args.len() == 1 {
                    if let syn::GenericArgument::Type(ref t) = ab.args[0] {
                        return Some(t);
                    }
                }
            }
        }
        None
    }
    fn is_builder(f: syn::Field) -> bool {
        for attr in &f.attrs {
            if attr.path.is_ident("builder") {
                return true;
            }
        }
        false
    }
    let optionized = struct_data.fields.iter().map(|f| {
        let fident = &f.ident;
        let fty = &f.ty;
        if ty_is_option(&f.ty).is_some() {
            quote! {
                #fident: #fty
            }
        } else {
            quote! {
                #fident: std::option::Option<#fty>
            }
        }
    });

    let methods = struct_data.fields.iter().map(|f| {
        let name = &f.ident;
        let ty = &f.ty;
        if let Some(ty) = ty_is_option(ty) {
            quote! {
                pub fn #name(&mut self, #name: #ty) -> &mut Self {
                    self.#name = Some(#name);
                    self
                }
            }
        } else {
            quote! {
                pub fn #name(&mut self, #name: #ty) -> &mut Self {
                    self.#name = Some(#name);
                    self
                }
            }
        }
    });

    let none_fields = struct_data.fields.iter().map(|f| {
        let name = &f.ident;
        quote! { #name: None }
    });

    let build_fields = struct_data.fields.iter().map(|f| {
        let name = &f.ident;

        if ty_is_option(&f.ty).is_some() {
            quote! {
                #name: self.#name.clone(),
            }
        } else {
            quote! {
                #name: self.#name.clone().ok_or(concat!(stringify!(#name), " is not set"))?,
            }
        }
    });

    let quote = quote! {
        struct #bident {
            #(#optionized,)*
        }
        impl #bident {
            #(#methods)*

            pub fn build(&self) -> Result<#name, Box<dyn std::error::Error>> {
                Ok(#name {
                    #(#build_fields)*
                })
            }
        }
        impl #name {
            pub fn builder() -> #bident  {
                #bident {
                    #(#none_fields,)*
                }
            }
        }
    };
    quote.into()
}
