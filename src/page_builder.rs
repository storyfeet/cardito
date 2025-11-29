use crate::build_config::BuildConfig;
use crate::template_set::TemplateSet;
use card_format::Card;
use err_tools::*;
use templito::KV;

pub struct PageBuilder {
    front: TemplateSet,
    back: Option<TemplateSet>,
}

impl PageBuilder {
    pub fn new(front: TemplateSet, back: Option<TemplateSet>) -> Self {
        return Self {
            front: front,
            back: back,
        };
    }

    pub fn build_page_files<'a, IT: Clone + Iterator<Item = (usize, (&'a Card, usize, usize))>>(
        &self,
        mut cards: IT,
        bc: &mut BuildConfig,
    ) -> anyhow::Result<Vec<String>> {
        let mut card_backs = cards.clone();
        //Get the right template files
        let mut i = 0;
        let mut res = Vec::new();

        loop {
            let f_res = self.front.build_page_file(i, &mut cards, bc)?;
            if let Some(r) = &f_res {
                res.push(r.clone());
            }

            if let Some(bk) = &self.back {
                let b_res = bk.build_page_file(i, &mut card_backs, bc)?;
                if let Some(r) = b_res {
                    res.push(r);
                }
            }

            if f_res == None {
                return Ok(res);
            }
            i += 1;
        }
    }
}
