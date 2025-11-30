use crate::build_config::BuildConfig;
use crate::template_set::TemplateSet;
use card_format::Card;
use err_tools::*;
use std::collections::HashMap;
use templito::TData;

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

    pub fn build<'a, IT: Clone + Iterator<Item = (usize, (&'a Card, usize, usize))>>(
        &self,
        cards: &mut IT,
        bc: &mut BuildConfig,
    ) -> anyhow::Result<Vec<String>> {
        match bc.multipage.clone() {
            Some(fname) => {
                let content_string = self.build_multi_page_file(cards, bc)?;

                std::fs::write(&fname, content_string)
                    .e_string(format!("cannot write file {:?}", &fname))?;
                return Ok(vec![fname]);
            }
            None => {
                return self.build_page_files(cards, bc);
            }
        }
    }

    pub fn build_page_files<'a, IT: Clone + Iterator<Item = (usize, (&'a Card, usize, usize))>>(
        &self,
        cards: &mut IT,
        bc: &mut BuildConfig,
    ) -> anyhow::Result<Vec<String>> {
        let mut card_backs = cards.clone();
        //Get the right template files
        let mut i = 0;
        let mut res = Vec::new();

        loop {
            let f_res = self.front.build_page_file(i, cards, bc, false)?;
            if let Some(r) = &f_res {
                res.push(r.clone());
            }

            if let Some(bk) = &self.back {
                let b_res = bk.build_page_file(i, &mut card_backs, bc, true)?;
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

    pub fn build_multi_page_file<
        'a,
        IT: Clone + Iterator<Item = (usize, (&'a Card, usize, usize))>,
    >(
        &self,
        cards: &mut IT,
        bc: &mut BuildConfig,
    ) -> anyhow::Result<String> {
        let mut card_backs = cards.clone();
        let mut page_num = 1;
        let mut result = String::new();

        loop {
            let f_res = self.front.build_page_string(page_num, cards, bc, false)?;
            if let Some(r) = &f_res {
                result.push_str(r);
                page_num += 1;
            }

            if let Some(bk) = &self.back {
                let b_res = bk.build_page_string(page_num, &mut card_backs, bc, true)?;
                if let Some(r) = &b_res {
                    result.push_str(r);
                    page_num += 1;
                }
            }

            if f_res == None {
                break;
            }
        }

        if let Some(wrap) = bc.tman.get("file_wrap").map(|c| c.clone()) {
            let mut map = HashMap::new();
            map.insert("content".to_string(), TData::String(result.clone()));
            map.insert("num_pages".to_string(), TData::UInt(page_num - 1));
            let wrap_res = wrap.run(&[&map, &bc.config], &mut bc.tman, &bc.fman)?;
            return Ok(wrap_res);
        }

        Ok(result)
    }
}
