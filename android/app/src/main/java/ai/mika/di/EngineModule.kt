package ai.mika.di

import ai.mika.engine.EngineRepository
import ai.mika.engine.RealEngineRepository
import dagger.Binds
import dagger.Module
import dagger.hilt.InstallIn
import dagger.hilt.components.SingletonComponent
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
abstract class EngineModule {
    @Binds
    @Singleton
    abstract fun bindEngineRepository(impl: RealEngineRepository): EngineRepository
}
