use std::rc::Rc;

pub struct EntityTemplate<'a> {
    name: String,
    sprite: Option<sdl3::render::Texture<'a>>,
}

pub struct Entity<'a> {
    template: Rc<EntityTemplate<'a>>,
    position: glam::Vec2,
}

pub struct EntityMan<'a> {
    entity_templates: Vec<Rc<EntityTemplate<'a>>>,
    entities: Vec<Entity<'a>>,
}

impl<'a> EntityMan<'a> {
    pub fn new() -> Self {
        Self {
            entity_templates: vec![],
            entities: vec![],
        }
    }

    pub fn init_template_raw(&mut self, name: &str, sprite: Option<sdl3::render::Texture<'a>>) {
        self.entity_templates.push(Rc::new(EntityTemplate {
            name: name.to_string(),
            sprite,
        }));
    }

    pub fn init_template_file(&mut self, path: std::path::PathBuf) -> Result<(), ()> {
        if path.is_dir() {
            return Err(());
        }

        Ok(())
    }

    pub fn init_templates_dir(&mut self, path: std::path::PathBuf) -> Result<(), ()> {
        if !path.is_dir() {
            return Err(());
        }

        Ok(())
    }
}
